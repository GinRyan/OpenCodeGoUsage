use chrono::Local;
use serde_json::json;

use crate::config::{load_config, save_config};
use crate::usage::{query_usage, UsageData};

#[derive(Debug, Default)]
pub struct CliArgs {
    pub mode_gui: bool,
    pub cli: bool,
    pub json: bool,
    pub key: Option<String>,
    pub set_key: Option<String>,
    pub interval: Option<u64>,
    pub version: bool,
    pub help: bool,
}

pub fn print_help() {
    println!("OpenCode Go Usage - Credits 用量查询小工具");
    println!();
    println!("用法:");
    println!("  opencode-go-usage                         启动 GUI 小挂件（默认）");
    println!("  opencode-go-usage --cli                   仅命令行：读取配置 → 查询一次 → 打印表格后退出");
    println!("  opencode-go-usage --cli --json            CLI 下输出原始 UsageData JSON");
    println!("  opencode-go-usage --cli --key <k>         临时指定 Key 查询（不覆盖已存配置）");
    println!("  opencode-go-usage --set-key <k>           将 Key 写入配置并退出");
    println!("  opencode-go-usage --cli --interval <s>    临时指定自动刷新秒数（结合 CLI 定时打印）");
    println!("  opencode-go-usage --version              打印版本");
    println!("  opencode-go-usage --help                 打印帮助");
    println!();
    println!("退出码: 成功 0 / 查询失败 1 / 未配置 Key 2 / 参数错误 3");
}

impl CliArgs {
    pub fn parse() -> Result<CliArgs, String> {
        let argv: Vec<String> = std::env::args().skip(1).collect();
        // If no args at all, GUI mode.
        if argv.is_empty() {
            return Ok(CliArgs { mode_gui: true, ..Default::default() });
        }

        let mut args = CliArgs::default();
        let mut i = 0;
        while i < argv.len() {
            let arg = argv[i].as_str();
            match arg {
                "--cli" => args.cli = true,
                "--json" => args.json = true,
                "--version" => args.version = true,
                "--help" | "-h" => args.help = true,
                "--key" => {
                    i += 1;
                    if i >= argv.len() {
                        return Err("--key 需要提供一个值".to_string());
                    }
                    args.key = Some(argv[i].clone());
                }
                "--set-key" => {
                    i += 1;
                    if i >= argv.len() {
                        return Err("--set-key 需要提供一个值".to_string());
                    }
                    args.set_key = Some(argv[i].clone());
                }
                "--interval" => {
                    i += 1;
                    if i >= argv.len() {
                        return Err("--interval 需要提供一个值".to_string());
                    }
                    match argv[i].parse::<u64>() {
                        Ok(v) => args.interval = Some(v),
                        Err(_) => return Err(format!("--interval 需要一个数字，收到: {}", argv[i])),
                    }
                }
                other => return Err(format!("未知参数: {other}")),
            }
            i += 1;
        }

        // --json implies --cli
        if args.json {
            args.cli = true;
        }

        Ok(args)
    }
}

fn fmt_reset(resets_at: &Option<String>) -> String {
    match resets_at {
        Some(iso) => match chrono::DateTime::parse_from_rfc3339(iso) {
            Ok(dt) => {
                let local = dt.with_timezone(&Local);
                format!("重置于 {}", local.format("%Y-%m-%d %H:%M"))
            }
            Err(_) => String::new(),
        },
        None => String::new(),
    }
}

fn print_text(data: &UsageData) {
    println!("OpenCode Go Usage");
    for w in &data.windows {
        let pct = match w.percent {
            Some(p) => format!("{:.1}%", p),
            None => "—".to_string(),
        };
        let status = if w.status != "ok" {
            format!(" [状态异常({})]", w.status)
        } else {
            String::new()
        };
        let reset = fmt_reset(&w.resets_at);
        if reset.is_empty() {
            println!("{:<6}: {:<8}{}", w.label, pct, status);
        } else {
            println!("{:<6}: {:<8}({}){}", w.label, pct, reset, status);
        }
    }
    if data.windows.is_empty() {
        println!("（响应中没有可识别的用量窗口）");
    }
    let updated = chrono::DateTime::from_timestamp_millis(data.fetched_at as i64)
        .map(|dt| dt.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default();
    println!("更新时间 : {updated}");
}

fn print_json(data: &UsageData) {
    let value = json!({
        "windows": data.windows,
        "raw": data.raw,
        "fetched_at": data.fetched_at,
    });
    println!("{}", serde_json::to_string_pretty(&value).unwrap_or_default());
}

/// Run the CLI branch. Returns the process exit code.
pub async fn run_cli(args: CliArgs) -> i32 {
    // --set-key writes and exits (must come before key checks).
    if let Some(key) = &args.set_key {
        let mut cfg = load_config();
        cfg.set_api_key(key);
        if let Err(e) = save_config(&cfg) {
            eprintln!("保存配置失败: {e}");
            return 3;
        }
        println!("API Key 已保存到配置");
        return 0;
    }

    let mut cfg = load_config();
    let api_key = args
        .key
        .clone()
        .or_else(|| cfg.get_api_key())
        .filter(|k| !k.trim().is_empty());

    let api_key = match api_key {
        Some(k) => k,
        None => {
            eprintln!("未配置 API Key，请使用 --set-key <key> 或 --key <key>");
            return 2;
        }
    };

    if args.interval.is_some() {
        cfg.refresh_seconds = args.interval.unwrap();
    }
    let interval = cfg.refresh_seconds;

    // Loop: print once now, then every `interval` seconds until killed.
    loop {
        match query_usage(&api_key, 15).await {
            Ok(data) => {
                if args.json {
                    print_json(&data);
                } else {
                    print_text(&data);
                }
                if args.interval.is_none() {
                    return 0;
                }
                eprintln!("");
                eprintln!("(每 {} 秒刷新一次，Ctrl+C 退出)", interval);
                tokio::time::sleep(std::time::Duration::from_secs(interval)).await;
            }
            Err(e) => {
                eprintln!("查询失败: {}", e.user_message());
                return 1;
            }
        }
    }
}
