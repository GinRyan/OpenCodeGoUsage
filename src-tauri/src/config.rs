use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const XOR_KEY: &[u8] = b"opencode-go-usage-obfuscation-v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
    pub x: f64,
    pub y: f64,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self { x: 120.0, y: 80.0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub api_key_enc: String,
    pub auto_refresh: bool,
    pub refresh_seconds: u64,
    pub theme: String,
    pub window: WindowConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            api_key_enc: String::new(),
            auto_refresh: true,
            refresh_seconds: 600,
            theme: "auto".to_string(),
            window: WindowConfig::default(),
        }
    }
}

fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("opencode-go-usage")
}

fn config_file() -> PathBuf {
    config_dir().join("config.json")
}

pub fn load_config() -> AppConfig {
    let path = config_file();
    match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<AppConfig>(&text) {
            Ok(cfg) => cfg.normalized(),
            Err(_) => AppConfig::default(),
        },
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("无法创建配置目录: {e}"))?;
    let path = config_file();
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(cfg).map_err(|e| format!("序列化配置失败: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("写入配置失败: {e}"))?;
    let _ = fs::remove_file(&path);
    fs::rename(&tmp, &path).map_err(|e| format!("保存配置失败: {e}"))?;

    // Unix: restrict permissions to owner only (0600)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

impl AppConfig {
    fn normalized(mut self) -> Self {
        const VALID_INTERVALS: &[u64] = &[60, 120, 300, 600, 1800, 3600];
        if !VALID_INTERVALS.contains(&self.refresh_seconds) {
            self.refresh_seconds = 600;
        }
        if !["auto", "dark", "light"].contains(&self.theme.as_str()) {
            self.theme = "auto".to_string();
        }
        self
    }

    pub fn has_key(&self) -> bool {
        !self.api_key_enc.is_empty()
    }

    pub fn get_api_key(&self) -> Option<String> {
        deobfuscate(&self.api_key_enc)
    }

    pub fn set_api_key(&mut self, key: &str) {
        self.api_key_enc = obfuscate(key);
    }

    pub fn clear_api_key(&mut self) {
        self.api_key_enc.clear();
    }
}

/// Simple XOR + base64 obfuscation. This is NOT strong encryption; it only
/// prevents casual inspection of the config file.
fn obfuscate(plain: &str) -> String {
    base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        plain
            .as_bytes()
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ XOR_KEY[i % XOR_KEY.len()])
            .collect::<Vec<u8>>(),
    )
}

fn deobfuscate(_encoded: &str) -> Option<String> {
    if _encoded.is_empty() {
        return None;
    }
    let decoded = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, _encoded).ok()?;
    let bytes: Vec<u8> = decoded
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ XOR_KEY[i % XOR_KEY.len()])
        .collect();
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obfuscation_roundtrip() {
        let key = "sk-test-12345";
        let enc = obfuscate(key);
        assert_ne!(enc, key);
        assert_eq!(deobfuscate(&enc).unwrap(), key);
    }
}
