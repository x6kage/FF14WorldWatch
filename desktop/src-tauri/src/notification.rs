//! Cross-platform desktop notifications.
//!
//! - Windows: WinRT Toast with correct app branding and Action Center control
//! - macOS: osascript display notification
//! - Linux: notify-send
//!
//! Sound playback uses `rodio` on all platforms for consistent volume control.

use std::path::{Path, PathBuf};

#[cfg(not(windows))]
use std::process::Command;

const SOUND_SE10: &[u8] = include_bytes!("sounds/se10.wav");
const SOUND_SE13: &[u8] = include_bytes!("sounds/se13.wav");
const SOUND_SE15: &[u8] = include_bytes!("sounds/se15.wav");
const SOUND_DUTY_READY: &[u8] = include_bytes!("sounds/duty_ready.wav");

#[derive(Clone)]
pub enum SoundSource {
    /// OS default notification sound.
    Default,
    Builtin(&'static [u8]),
    Custom(PathBuf),
    None,
}

pub fn builtin_by_name(name: &str) -> Option<SoundSource> {
    match name {
        "se10" => Some(SoundSource::Builtin(SOUND_SE10)),
        "se13" => Some(SoundSource::Builtin(SOUND_SE13)),
        "se15" => Some(SoundSource::Builtin(SOUND_SE15)),
        "duty_ready" => Some(SoundSource::Builtin(SOUND_DUTY_READY)),
        _ => Option::None,
    }
}

fn play_builtin(data: &'static [u8], vol: f32) {
    std::thread::spawn(move || {
        let cursor = std::io::Cursor::new(data);
        play_from_reader(cursor, vol);
    });
}

fn play_custom_sound(path: &Path, volume: f32) {
    let path = path.to_path_buf();
    let vol = volume.clamp(0.0, 1.0);
    std::thread::spawn(move || {
        let file = match std::fs::File::open(&path) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("FF14 World Watch: cannot open sound file: {e}");
                return;
            }
        };
        play_from_reader(std::io::BufReader::new(file), vol);
    });
}

fn play_from_reader<R: std::io::Read + std::io::Seek + Send + Sync + 'static>(reader: R, vol: f32) {
    let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
        eprintln!("FF14 World Watch: no audio output device");
        return;
    };
    let sink = match rodio::Sink::try_new(&handle) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("FF14 World Watch: cannot create audio sink: {e}");
            return;
        }
    };
    sink.set_volume(vol);
    match rodio::Decoder::new(reader) {
        Ok(source) => {
            sink.append(source);
            sink.sleep_until_end();
        }
        Err(e) => {
            eprintln!("FF14 World Watch: cannot decode sound: {e}");
        }
    }
}

// -----------------------------------------------------------------------
// Windows — WinRT Toast
// -----------------------------------------------------------------------

#[cfg(windows)]
pub fn show_toast(title: &str, body: &str, persistent: bool, sound: &SoundSource, volume: f32) {
    let silent = !matches!(sound, SoundSource::Default);
    if let Err(e) = show_toast_win(title, body, persistent, silent) {
        eprintln!("FF14 World Watch: toast error: {e}");
    }
    let vol = volume.clamp(0.0, 1.0);
    match sound {
        SoundSource::Builtin(data) => play_builtin(data, vol),
        SoundSource::Custom(path) => play_custom_sound(path, vol),
        _ => {}
    }
}

#[cfg(windows)]
fn show_toast_win(
    title: &str,
    body: &str,
    persistent: bool,
    silent: bool,
) -> windows::core::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex;
    use windows::core::{Interface, HSTRING};
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::Foundation::{DateTime, IReference, PropertyValue};
    use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};

    static COUNTER: AtomicU64 = AtomicU64::new(0);
    static PREV_TAG: Mutex<Option<String>> = Mutex::new(None);

    const APP_ID: &str = "com.ff14.worldstatus.watch";
    const GROUP: &str = "ff14ww";

    if let Ok(prev) = PREV_TAG.lock() {
        if let Some(ref old_tag) = *prev {
            let _ = remove_from_history(old_tag);
        }
    }

    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tag = format!("ff14ww-{seq}");

    let audio_tag = if silent {
        "<audio silent=\"true\"/>"
    } else {
        ""
    };
    let xml = format!(
        "<toast>\
           <visual>\
             <binding template=\"ToastGeneric\">\
               <text>{}</text>\
               <text>{}</text>\
             </binding>\
           </visual>\
           {audio_tag}\
         </toast>",
        xml_escape(title),
        xml_escape(body),
    );

    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(xml.as_str()))?;

    let notification = ToastNotification::CreateToastNotification(&doc)?;
    notification.SetTag(&HSTRING::from(tag.as_str()))?;
    notification.SetGroup(&HSTRING::from(GROUP))?;

    if !persistent {
        const UNIX_EPOCH_FT: i64 = 11_644_473_600 * 10_000_000;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        let expiry_ft = UNIX_EPOCH_FT
            + now.as_secs() as i64 * 10_000_000
            + now.subsec_nanos() as i64 / 100
            + 5 * 10_000_000;
        let dt = DateTime {
            UniversalTime: expiry_ft,
        };
        let iref: IReference<DateTime> = PropertyValue::CreateDateTime(dt)?.cast()?;
        notification.SetExpirationTime(&iref)?;
    }

    let app_id = HSTRING::from(APP_ID);
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&app_id)?;
    notifier.Show(&notification)?;

    if !persistent {
        if let Ok(mut prev) = PREV_TAG.lock() {
            *prev = Some(tag.clone());
        }
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(3));
            let _ = remove_from_history(&tag);
        });
    } else if let Ok(mut prev) = PREV_TAG.lock() {
        *prev = None;
    }

    Ok(())
}

#[cfg(windows)]
fn remove_from_history(tag: &str) -> windows::core::Result<()> {
    use windows::core::HSTRING;
    use windows::UI::Notifications::ToastNotificationManager;

    let history = ToastNotificationManager::History()?;
    history.RemoveGroupedTagWithId(
        &HSTRING::from(tag),
        &HSTRING::from("ff14ww"),
        &HSTRING::from("com.ff14.worldstatus.watch"),
    )
}

#[cfg(windows)]
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

// -----------------------------------------------------------------------
// macOS — osascript display notification
// -----------------------------------------------------------------------

#[cfg(target_os = "macos")]
pub fn show_toast(title: &str, body: &str, _persistent: bool, sound: &SoundSource, volume: f32) {
    let t = applescript_escape(title, 200);
    let b = applescript_escape(body, 2000);
    let sound_part = if !matches!(sound, SoundSource::Default) {
        ""
    } else {
        " sound name \"default\""
    };
    let script = format!("display notification \"{b}\" with title \"{t}\"{sound_part}");
    let _ = Command::new("osascript").args(["-e", &script]).output();

    let vol = volume.clamp(0.0, 1.0);
    match sound {
        SoundSource::Builtin(data) => play_builtin(data, vol),
        SoundSource::Custom(path) => play_custom_sound(path, vol),
        _ => {}
    }
}

#[cfg(target_os = "macos")]
fn applescript_escape(s: &str, max_len: usize) -> String {
    s.chars()
        .take(max_len)
        .map(|c| match c {
            '\\' => "\\\\".to_string(),
            '"' => "\\\"".to_string(),
            '\n' => " ".to_string(),
            other => other.to_string(),
        })
        .collect()
}

// -----------------------------------------------------------------------
// Linux — notify-send
// -----------------------------------------------------------------------

#[cfg(all(not(windows), not(target_os = "macos")))]
pub fn show_toast(title: &str, body: &str, persistent: bool, sound: &SoundSource, volume: f32) {
    let summary = &title[..title.len().min(128)];
    let body_trunc = &body[..body.len().min(16000)];
    let mut argv = vec![
        "notify-send".to_string(),
        "-a".to_string(),
        "FF14 World Watch".to_string(),
        "-u".to_string(),
        "normal".to_string(),
    ];
    if !persistent {
        argv.extend([
            "-e".to_string(),
            "-h".to_string(),
            "int:transient:1".to_string(),
        ]);
    }
    argv.push(summary.to_string());
    argv.push(body_trunc.to_string());

    let args: Vec<&str> = argv.iter().map(|s| s.as_str()).collect();
    let _ = Command::new(args[0]).args(&args[1..]).output();

    let vol = volume.clamp(0.0, 1.0);
    match sound {
        SoundSource::Builtin(data) => play_builtin(data, vol),
        SoundSource::Custom(path) => play_custom_sound(path, vol),
        _ => {}
    }
}
