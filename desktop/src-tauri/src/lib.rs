mod notification;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use ff14crawler::{NotifyKind, SharedDcCounts};
use serde_json::Value;
use tauri::{
    menu::{Menu, MenuItem},
    path::BaseDirectory,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, RunEvent, State, WindowEvent,
};

const MAIN_WINDOW_LABEL: &str = "main";

// -----------------------------------------------------------------------
// Watch-config path helpers
// -----------------------------------------------------------------------

fn dev_repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("src-tauri has parent desktop/")
        .parent()
        .expect("desktop/ has parent repo root")
        .to_path_buf()
}

fn is_packaged(app: &AppHandle) -> bool {
    app.path()
        .resolve("icons/icon.ico", BaseDirectory::Resource)
        .ok()
        .is_some_and(|p| p.is_file())
}

fn watch_config_path(app: &AppHandle) -> Result<PathBuf, String> {
    if is_packaged(app) {
        let dir = app.path().config_dir().map_err(|e| e.to_string())?;
        Ok(dir.join("FF14 World Watch").join("FF14WorldWatch.json"))
    } else {
        Ok(dev_repo_root().join("FF14WorldWatch.json"))
    }
}

use notification::SoundSource;

fn build_sound_map(cfg: Option<&Value>) -> HashMap<NotifyKind, SoundSource> {
    let raw = ff14crawler::config::notification_sounds_from_config(cfg);

    let mut map = HashMap::new();
    for kind in NotifyKind::ALL {
        let resolved = match raw.get(kind.as_str()).map(|s| s.as_str()) {
            Some("none") => SoundSource::None,
            Some("default") | None => SoundSource::Default,
            Some(name) => {
                if let Some(builtin) = notification::builtin_by_name(name) {
                    builtin
                } else {
                    let p = PathBuf::from(name);
                    if p.is_file() {
                        SoundSource::Custom(p)
                    } else {
                        eprintln!(
                            "FF14 World Watch: sound not found: {name} (falling back to default)",
                        );
                        SoundSource::Default
                    }
                }
            }
        };
        map.insert(kind, resolved);
    }
    map
}

// -----------------------------------------------------------------------
// Crawler state
// -----------------------------------------------------------------------

pub struct CrawlerState {
    handle: Mutex<Option<ff14crawler::CrawlerHandle>>,
    shared_dc_counts: SharedDcCounts,
    has_started: AtomicBool,
}

impl Default for CrawlerState {
    fn default() -> Self {
        Self {
            handle: Mutex::new(None),
            shared_dc_counts: Arc::new(Mutex::new(None)),
            has_started: AtomicBool::new(false),
        }
    }
}

/// Shared notification volume (0–100), updated live from the UI.
pub struct SharedVolume(pub Arc<AtomicU32>);

/// When true, the main window close button hides to tray (default).
pub struct CloseToTray(pub Mutex<bool>);

fn close_to_tray_from_watch_json(json: &str) -> bool {
    serde_json::from_str::<Value>(json)
        .ok()
        .and_then(|v| v.get("close_to_tray")?.as_bool())
        .unwrap_or(true)
}

fn read_close_to_tray_from_disk(app: &AppHandle) -> bool {
    let Ok(p) = watch_config_path(app) else {
        return true;
    };
    let Ok(raw) = std::fs::read_to_string(p) else {
        return true;
    };
    close_to_tray_from_watch_json(&raw)
}

fn stop_crawler(state: &CrawlerState) {
    if let Ok(mut g) = state.handle.lock() {
        if let Some(mut handle) = g.take() {
            handle.stop();
        }
    }
}

fn spawn_crawler(app: &AppHandle, state: &CrawlerState) -> Result<(), String> {
    stop_crawler(state);
    let is_restart = state.has_started.swap(true, Ordering::SeqCst);
    let config_path = watch_config_path(app)?;

    let cfg_data = std::fs::read_to_string(&config_path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok());
    let sound_map = build_sound_map(cfg_data.as_ref());

    let init_vol = ff14crawler::config::notification_volume_from_config(cfg_data.as_ref());
    let vol_arc = app
        .try_state::<SharedVolume>()
        .map(|s| s.0.clone())
        .unwrap_or_else(|| Arc::new(AtomicU32::new(0)));
    vol_arc.store((init_vol * 100.0) as u32, Ordering::Relaxed);
    let vol_ref = vol_arc.clone();

    let notify: ff14crawler::NotifyFn = Box::new(move |kind, title, body, persistent| {
        let snd = sound_map
            .get(&kind)
            .cloned()
            .unwrap_or(SoundSource::Default);
        let vol = vol_ref.load(Ordering::Relaxed).min(100) as f32 / 100.0;
        notification::show_toast(title, body, persistent, &snd, vol);
    });

    let shared = state.shared_dc_counts.clone();
    let handle = ff14crawler::spawn_crawler(config_path, notify, shared, is_restart);
    if let Ok(mut g) = state.handle.lock() {
        *g = Some(handle);
    }
    Ok(())
}

// -----------------------------------------------------------------------
// Tauri commands
// -----------------------------------------------------------------------

#[tauri::command]
fn restart_crawler(app: AppHandle, state: State<CrawlerState>) -> Result<(), String> {
    spawn_crawler(&app, state.inner())
}

#[tauri::command]
fn set_notification_volume(value: u32, vol: State<SharedVolume>) {
    vol.0.store(value.min(100), Ordering::Relaxed);
}

#[tauri::command]
fn list_worlds(url: String) -> Result<String, String> {
    let url = url.trim();
    let full = format!("{}/", url.trim_end_matches('/'));
    let html = ff14crawler::http::lodestone_get(&full, 60)?;
    let groups = ff14crawler::parse::parse_world_statuses_by_dc(&html);
    serde_json::to_string(&serde_json::json!({
        "lodestone_url": full,
        "dataCenters": groups,
    }))
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_watch_config_path(app: AppHandle) -> Result<String, String> {
    let p = watch_config_path(&app)?;
    Ok(p.to_string_lossy().into_owned())
}

#[tauri::command]
fn read_watch_config(app: AppHandle) -> Result<String, String> {
    let p = watch_config_path(&app)?;
    if !p.is_file() {
        return Ok(String::from("{}"));
    }
    std::fs::read_to_string(&p).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_watch_config(app: AppHandle, json: String, tray: State<CloseToTray>) -> Result<(), String> {
    let p = watch_config_path(&app)?;
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, json.as_bytes()).map_err(|e| e.to_string())?;
    let v = close_to_tray_from_watch_json(&json);
    if let Ok(mut g) = tray.0.lock() {
        *g = v;
    }
    Ok(())
}

fn persist_close_to_tray_in_watch_file(app: &AppHandle, value: bool) -> Result<(), String> {
    let p = watch_config_path(app)?;
    if !p.is_file() {
        return Ok(());
    }
    let raw = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
    let mut v: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let Some(map) = v.as_object_mut() else {
        return Ok(());
    };
    map.insert("close_to_tray".to_string(), Value::Bool(value));
    let out = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
    std::fs::write(&p, out).map_err(|e| e.to_string())
}

#[tauri::command]
fn pick_sound_file() -> Result<Option<String>, String> {
    let file = rfd::FileDialog::new()
        .add_filter("Audio", &["wav", "mp3", "ogg", "flac"])
        .pick_file();
    Ok(file.map(|p| p.to_string_lossy().into_owned()))
}

#[tauri::command]
fn set_close_to_tray(app: AppHandle, value: bool, tray: State<CloseToTray>) -> Result<(), String> {
    let mut g = tray.0.lock().map_err(|e| e.to_string())?;
    *g = value;
    drop(g);
    persist_close_to_tray_in_watch_file(&app, value)
}

// -----------------------------------------------------------------------
// Window / tray
// -----------------------------------------------------------------------

fn show_main_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn setup_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let show = MenuItem::with_id(app, "show", "Show window", true, None::<&str>)?;
    let restart = MenuItem::with_id(app, "restart", "Restart crawler", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit (stop crawler)", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &restart, &quit])?;

    let icon = app
        .default_window_icon()
        .ok_or("default window icon missing")?
        .clone();

    let _tray = TrayIconBuilder::with_id("world_watch_tray")
        .icon(icon)
        .tooltip("FF14 World Watch")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app_handle, event| match event.id.as_ref() {
            "show" => show_main_window(app_handle),
            "restart" => {
                if let Some(st) = app_handle.try_state::<CrawlerState>() {
                    let _ = spawn_crawler(app_handle, st.inner());
                }
            }
            "quit" => {
                eprintln!("FF14 World Watch: Quit requested from tray");
                if let Some(st) = app_handle.try_state::<CrawlerState>() {
                    stop_crawler(st.inner());
                }
                app_handle.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button,
                button_state,
                ..
            } = event
            {
                if button == MouseButton::Left && button_state == MouseButtonState::Down {
                    show_main_window(tray.app_handle());
                }
            }
        })
        .build(app)?;
    Ok(())
}

// -----------------------------------------------------------------------
// Entry point
// -----------------------------------------------------------------------

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let crawler_state = CrawlerState::default();

    let app = tauri::Builder::default()
        .manage(crawler_state)
        .manage(SharedVolume(Arc::new(AtomicU32::new(100))))
        .invoke_handler(tauri::generate_handler![
            list_worlds,
            get_watch_config_path,
            read_watch_config,
            save_watch_config,
            set_close_to_tray,
            restart_crawler,
            pick_sound_file,
            set_notification_volume
        ])
        .setup(|app| {
            let ct = read_close_to_tray_from_disk(app.handle());
            app.manage(CloseToTray(Mutex::new(ct)));
            let state = app.state::<CrawlerState>();
            if let Err(e) = spawn_crawler(app.handle(), state.inner()) {
                eprintln!("FF14 World Watch: could not start crawler: {e}");
            }
            setup_tray(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == MAIN_WINDOW_LABEL {
                    let minimize = window
                        .app_handle()
                        .try_state::<CloseToTray>()
                        .and_then(|t| t.0.lock().ok().map(|g| *g))
                        .unwrap_or(true);
                    if minimize {
                        api.prevent_close();
                        let _ = window.hide();
                    } else {
                        if let Some(st) = window.app_handle().try_state::<CrawlerState>() {
                            stop_crawler(st.inner());
                        }
                        window.app_handle().exit(0);
                    }
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            if let Some(st) = app_handle.try_state::<CrawlerState>() {
                stop_crawler(st.inner());
            }
        }
    });
}
