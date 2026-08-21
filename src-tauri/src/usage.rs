use chrono::Utc;
use serde::Serialize;
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

pub const API_URL: &str = "https://opencode.ai/zen/go/v1/usage";

#[derive(Debug, Clone, Serialize)]
pub struct UsageData {
    pub windows: Vec<UsageWindow>,
    pub raw: Value,
    pub fetched_at: u128,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsageWindow {
    pub key: String,
    pub label: String,
    pub status: String,
    pub percent: Option<f64>,
    pub resets_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub absolute: Option<AbsoluteUsage>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AbsoluteUsage {
    pub remaining: Option<f64>,
    pub used: Option<f64>,
    pub total: Option<f64>,
}

/// Order by known priority, then known aliases, then keep unknown keys.
const KNOWN_ORDER: &[&str] = &["rolling", "weekly", "monthly"];
const KNOWN_ALIASES: &[&str] = &["daily", "hourly"];

fn label_for(key: &str) -> String {
    match key {
        "rolling" => "滚动额度".to_string(),
        "weekly" => "周额度".to_string(),
        "monthly" => "月额度".to_string(),
        "daily" => "日额度".to_string(),
        "hourly" => "小时额度".to_string(),
        other => other.to_string(),
    }
}

fn priority_for(key: &str) -> usize {
    if let Some(pos) = KNOWN_ORDER.iter().position(|k| *k == key) {
        return pos;
    }
    if let Some(pos) = KNOWN_ALIASES.iter().position(|k| *k == key) {
        return KNOWN_ORDER.len() + pos;
    }
    KNOWN_ORDER.len() + KNOWN_ALIASES.len() + 100
}

#[derive(Debug)]
pub struct QueryError {
    pub kind: ErrorKind,
    pub detail: String,
}

#[derive(Debug)]
pub enum ErrorKind {
    Http { status: u16 },
    Network,
    InvalidJson,
    Parse,
    MissingUsage,
}

impl QueryError {
    pub fn user_message(&self) -> String {
        match &self.kind {
            ErrorKind::Http { status } if *status == 401 || *status == 403 => {
                "API Key 无效或已被禁用，请到设置中检查".to_string()
            }
            ErrorKind::Http { status } if *status == 429 => {
                "请求过于频繁，请稍后刷新".to_string()
            }
            ErrorKind::Http { status } if *status >= 500 => {
                format!("OpenCode Go 服务暂时不可用({status})")
            }
            ErrorKind::Http { status } => {
                format!("请求失败：HTTP {status}")
            }
            ErrorKind::Network => "网络连接失败，请检查网络".to_string(),
            ErrorKind::InvalidJson | ErrorKind::Parse => {
                "接口返回了无法识别的数据".to_string()
            }
            ErrorKind::MissingUsage => {
                "接口响应中缺少 usage 字段".to_string()
            }
        }
    }
}

fn timestamp_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub async fn query_usage(api_key: &str, timeout_secs: u64) -> Result<UsageData, QueryError> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| QueryError {
            kind: ErrorKind::Network,
            detail: e.to_string(),
        })?;

    let resp = client
        .get(API_URL)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| QueryError {
            kind: ErrorKind::Network,
            detail: e.to_string(),
        })?;

    let status = resp.status();
    if !status.is_success() {
        return Err(QueryError {
            kind: ErrorKind::Http {
                status: status.as_u16(),
            },
            detail: format!("HTTP {status}"),
        });
    }

    let text = resp.text().await.map_err(|e| QueryError {
        kind: ErrorKind::Network,
        detail: e.to_string(),
    })?;

    let value: Value = serde_json::from_str(&text).map_err(|_| QueryError {
        kind: ErrorKind::InvalidJson,
        detail: "响应不是合法 JSON".to_string(),
    })?;

    parse_usage_value(value)
}

/// Parse raw JSON into the unified UseData model. Tolerates missing/unknown
/// fields and dynamic window keys.
pub fn parse_usage_value(value: Value) -> Result<UsageData, QueryError> {
    let usage_obj = match value.get("usage") {
        Some(Value::Object(obj)) => obj,
        _ => {
            // usage missing entirely -> still return raw with no windows so the
            // frontend can show the raw text and a "字段未识别" hint.
            return Ok(UsageData {
                windows: vec![],
                raw: value,
                fetched_at: timestamp_ms(),
            });
        }
    };

    // Collect dynamic keys
    let mut keys: Vec<&String> = usage_obj.keys().collect();
    keys.sort_by_key(|k| priority_for(k.as_str()));

    let mut windows = Vec::new();
    for key in keys {
        let k = key.clone();
        let win_val = match usage_obj.get(&k) {
            Some(v) => v,
            None => continue,
        };
        let obj = match win_val.as_object() {
            Some(o) => o,
            None => continue,
        };

        let status = obj
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let percent = obj.get("percent").and_then(|v| v.as_f64());

        let resets_at = obj
            .get("resetsAt")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        // Optional absolute fields, if the API ever adds them.
        let remaining = obj.get("remaining").and_then(|v| v.as_f64());
        let used = obj.get("used").and_then(|v| v.as_f64());
        let total = obj.get("total").and_then(|v| v.as_f64());
        let absolute = if remaining.is_some() || used.is_some() || total.is_some() {
            Some(AbsoluteUsage { remaining, used, total })
        } else {
            None
        };

        windows.push(UsageWindow {
            label: label_for(&k),
            key: k,
            status,
            percent,
            resets_at,
            absolute,
        });
    }

    Ok(UsageData {
        windows,
        raw: value,
        fetched_at: timestamp_ms(),
    })
}

/// ResetsAt string used by tests only; retained for documentation parity.
#[allow(dead_code)]
pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(s: &str) -> UsageData {
        parse_usage_value(serde_json::from_str(s).unwrap()).unwrap()
    }

    #[test]
    fn parses_real_response_order() {
        let d = parse_str(
            r#"{"usage":{"rolling":{"status":"ok","percent":24,"resetsAt":"2026-08-20T05:38:34.912Z"},"weekly":{"status":"ok","percent":50,"resetsAt":"2026-08-24T00:00:00.912Z"},"monthly":{"status":"ok","percent":14,"resetsAt":"2026-09-18T01:23:25.912Z"}}}"#,
        );
        let keys: Vec<&str> = d.windows.iter().map(|w| w.key.as_str()).collect();
        assert_eq!(keys, vec!["rolling", "weekly", "monthly"]);
        assert_eq!(d.windows[0].percent, Some(24.0));
    }

    #[test]
    fn missing_percent_is_none() {
        let d = parse_str(r#"{"usage":{"rolling":{"status":"ok"}}}"#);
        assert_eq!(d.windows[0].percent, None);
    }

    #[test]
    fn missing_usage_keeps_raw() {
        let d = parse_str(r#"{"something":1}"#);
        assert!(d.windows.is_empty());
    }

    #[test]
    fn unknown_window_kept() {
        let d = parse_str(r#"{"usage":{"mystery":{"status":"ok","percent":5}}}"#);
        assert_eq!(d.windows.len(), 1);
        assert_eq!(d.windows[0].key, "mystery");
    }

    #[test]
    fn absolute_fields_extracted() {
        let d = parse_str(r#"{"usage":{"rolling":{"status":"ok","percent":10,"remaining":90,"used":10,"total":100}}}"#);
        let abs = d.windows[0].absolute.as_ref().unwrap();
        assert_eq!(abs.remaining, Some(90.0));
    }

    #[test]
    fn error_messages() {
        let e = QueryError { kind: ErrorKind::Http { status: 401 }, detail: "".into() };
        assert!(e.user_message().contains("API Key"));
        let e = QueryError { kind: ErrorKind::Network, detail: "".into() };
        assert!(e.user_message().contains("网络"));
    }
}
