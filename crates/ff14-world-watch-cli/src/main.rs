//! FF14 World Watch — standalone CLI crawler.
//!
//! Usage:
//!   ff14-world-crawler --list-worlds-json [--lodestone-url URL]
//!   ff14-world-crawler [--watch-config PATH] [--interval-sec N] ...

use std::path::PathBuf;
use std::process;

use ff14crawler::config::*;
use ff14crawler::constants::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--list-worlds-json") {
        let url = flag_value(&args, "--lodestone-url")
            .unwrap_or_else(|| DEFAULT_LODESTONE_URL.to_string());
        let url = format!("{}/", url.trim_end_matches('/'));
        run_list_worlds_json(&url);
        return;
    }

    if args.iter().any(|a| a == "-h" || a == "--help") {
        print_help();
        return;
    }

    run_daemon(&args);
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .map(|s| s.to_string())
}

fn run_list_worlds_json(url: &str) {
    match ff14crawler::http::lodestone_get(url, 60) {
        Ok(html) => {
            let groups = ff14crawler::parse::parse_world_statuses_by_dc(&html);
            let payload = serde_json::json!({
                "lodestone_url": url,
                "dataCenters": groups,
            });
            println!("{}", serde_json::to_string_pretty(&payload).unwrap());
        }
        Err(e) => {
            eprintln!("Error: {e}");
            process::exit(1);
        }
    }
}

fn run_daemon(args: &[String]) {
    let watch_path = flag_value(args, "--watch-config")
        .map(|s| {
            PathBuf::from(&s)
                .canonicalize()
                .unwrap_or_else(|_| PathBuf::from(s))
        })
        .unwrap_or_else(default_watch_config_path);

    let lodestone_url = flag_value(args, "--lodestone-url");
    let interval_sec = flag_value(args, "--interval-sec").and_then(|s| s.parse::<i64>().ok());
    let notification_locale = flag_value(args, "--notification-locale");

    let cfg_data = std::fs::read_to_string(&watch_path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
    let cfg = cfg_data.as_ref();

    let url = lodestone_url
        .map(|u| format!("{}/", u.trim_end_matches('/')))
        .or_else(|| resolve_lodestone_url(cfg))
        .unwrap_or_else(|| DEFAULT_LODESTONE_URL.to_string());
    let _locale = resolve_notification_locale(cfg, notification_locale.as_deref());
    let interval = interval_sec
        .map(clamp_interval)
        .or_else(|| interval_sec_from_config(cfg))
        .unwrap_or(DEFAULT_INTERVAL_SEC);
    let persistent = notification_persistent_from_config(cfg);

    eprintln!("FF14 World Watch CLI");
    eprintln!("  Lodestone: {url}");
    eprintln!("  Interval:  {interval}s");
    eprintln!("  Config:    {}", watch_path.display());
    eprintln!("  Press Ctrl+C to stop.");
    eprintln!();

    let notify: ff14crawler::NotifyFn = Box::new(move |kind, title, body, _p| {
        let p_flag = if persistent { "[P]" } else { "[T]" };
        eprintln!("--- {p_flag} [{kind}] {title} ---", kind = kind.as_str());
        eprintln!("{body}");
        eprintln!();

        cli_desktop_notify(title, body, persistent);
    });

    let shared_dc = ff14crawler::SharedDcCounts::default();
    let _handle = ff14crawler::spawn_crawler(watch_path, notify, shared_dc, false);

    loop {
        std::thread::park();
    }
}

#[cfg(target_os = "macos")]
fn cli_desktop_notify(title: &str, body: &str, _persistent: bool) {
    let t = title
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ");
    let b = body
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ");
    let script = format!("display notification \"{b}\" with title \"{t}\"");
    let _ = process::Command::new("osascript")
        .args(["-e", &script])
        .output();
}

#[cfg(all(not(windows), not(target_os = "macos")))]
fn cli_desktop_notify(title: &str, body: &str, persistent: bool) {
    let mut argv: Vec<&str> = vec!["notify-send", "-a", "FF14 World Watch", "-u", "normal"];
    if !persistent {
        argv.extend(["-e", "-h", "int:transient:1"]);
    }
    let summary = &title[..title.len().min(128)];
    let body_t = &body[..body.len().min(16000)];
    argv.push(summary);
    argv.push(body_t);
    let _ = process::Command::new(argv[0]).args(&argv[1..]).output();
}

#[cfg(windows)]
fn cli_desktop_notify(_title: &str, _body: &str, _persistent: bool) {
    // On Windows the Tauri app handles notifications via WinRT.
    // CLI mode prints to stderr only.
}

fn default_watch_config_path() -> PathBuf {
    if let Some(dir) = dirs_config_dir() {
        dir.join("FF14 World Watch").join("FF14WorldWatch.json")
    } else {
        PathBuf::from("FF14WorldWatch.json")
    }
}

fn dirs_config_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var("APPDATA").ok().map(PathBuf::from)
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var("HOME")
            .ok()
            .map(|h| PathBuf::from(h).join("Library/Application Support"))
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        std::env::var("XDG_CONFIG_HOME")
            .ok()
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var("HOME")
                    .ok()
                    .map(|h| PathBuf::from(h).join(".config"))
            })
    }
}

fn print_help() {
    eprintln!(
        "FF14 World Watch — CLI Crawler

USAGE:
  ff14-world-crawler [OPTIONS]
  ff14-world-crawler --list-worlds-json [--lodestone-url URL]

OPTIONS:
  --watch-config PATH         Watch config JSON path
  --lodestone-url URL         Lodestone world status page URL
  --interval-sec N            Seconds between polls (1-86400)
  --notification-locale LANG  ja or en
  --list-worlds-json          Fetch and print world list as JSON, then exit
  -h, --help                  Show this help
"
    );
}
