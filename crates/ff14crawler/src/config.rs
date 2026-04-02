//! Watch-config JSON readers, world filter, locale resolution.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::constants::*;

pub fn clamp_interval(n: i64) -> i64 {
    n.clamp(INTERVAL_SEC_MIN, INTERVAL_SEC_MAX)
}

pub fn clamp_notify_interval(n: i64) -> i64 {
    n.clamp(NOTIFY_INTERVAL_SEC_MIN, INTERVAL_SEC_MAX)
}

pub fn resolve_notification_locale(cfg: Option<&Value>, cli: Option<&str>) -> String {
    if let Some(l) = cli {
        if l == "ja" || l == "en" {
            return l.to_string();
        }
    }
    if let Some(c) = cfg {
        let raw = c
            .get("notification_locale")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_lowercase();
        if raw == "ja" || raw == "jp" {
            return "ja".into();
        }
        if raw == "en" {
            return "en".into();
        }
        let ll = c
            .get("lodestone_locale")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_lowercase();
        if ll == "jp" {
            return "ja".into();
        }
        if ["na", "eu", "de", "fr"].contains(&ll.as_str()) {
            return "en".into();
        }
    }
    "ja".into()
}

pub fn resolve_lodestone_url(cfg: Option<&Value>) -> Option<String> {
    let c = cfg?;
    let url = c
        .get("lodestone_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if !url.is_empty() {
        return Some(format!("{}/", url.trim_end_matches('/')));
    }
    let loc = c
        .get("lodestone_locale")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let loc = if loc == "ja" { "jp".to_string() } else { loc };
    if loc == "custom" {
        return None;
    }
    LODESTONE_LOCALE_URLS
        .get(loc.as_str())
        .map(|u| u.to_string())
}

pub fn interval_sec_from_config(cfg: Option<&Value>) -> Option<i64> {
    let c = cfg?;
    if let Some(v) = c.get("interval_sec").and_then(|v| v.as_i64()) {
        return Some(clamp_interval(v));
    }
    if let Some(v) = c.get("interval_min").and_then(|v| v.as_i64()) {
        return Some(clamp_interval(v * 60));
    }
    None
}

pub fn notify_open_interval_from_config(cfg: Option<&Value>, _poll: i64) -> i64 {
    if let Some(v) = cfg
        .and_then(|c| c.get("notify_open_interval_sec"))
        .and_then(|v| v.as_i64())
    {
        return clamp_notify_interval(v);
    }
    30
}

pub fn notification_persistent_from_config(cfg: Option<&Value>) -> bool {
    cfg.and_then(|c| c.get("notification_persistent"))
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

pub fn dc_congestion_dcs_from_config(cfg: Option<&Value>) -> Option<HashSet<String>> {
    let c = cfg?;
    let all_dcs: HashSet<String> = DC_REGION_MAP.keys().map(|s| s.to_string()).collect();
    let flag = c.get("notify_dc_congestion");
    let has_dcs = c.get("notify_dc_congestion_dcs").is_some();

    if flag == Some(&Value::Bool(false)) {
        return None;
    }
    if flag == Some(&Value::Bool(true)) {
        if let Some(arr) = c.get("notify_dc_congestion_dcs").and_then(|v| v.as_array()) {
            let names: HashSet<String> = arr
                .iter()
                .filter_map(|v| v.as_str())
                .filter(|s| DC_REGION_MAP.contains_key(s))
                .map(|s| s.to_string())
                .collect();
            return Some(if names.is_empty() { all_dcs } else { names });
        }
        return Some(all_dcs);
    }
    if !has_dcs {
        return None;
    }
    if let Some(arr) = c.get("notify_dc_congestion_dcs").and_then(|v| v.as_array()) {
        let names: HashSet<String> = arr
            .iter()
            .filter_map(|v| v.as_str())
            .filter(|s| DC_REGION_MAP.contains_key(s))
            .map(|s| s.to_string())
            .collect();
        if !names.is_empty() {
            return Some(names);
        }
        return Some(all_dcs);
    }
    None
}

pub fn dc_congestion_min_worlds_from_config(cfg: Option<&Value>) -> i64 {
    cfg.and_then(|c| c.get("notify_dc_congestion_min_worlds"))
        .and_then(|v| v.as_i64())
        .map(|n| n.clamp(1, 100))
        .unwrap_or(DC_TRAVEL_CONGESTED_COUNT_DEFAULT)
}

pub fn dc_congestion_repeat_interval_from_config(cfg: Option<&Value>) -> Option<i64> {
    let Some(c) = cfg else {
        return Some(300);
    };
    let Some(v) = c.get("notify_dc_congestion_repeat_interval_sec") else {
        return Some(300);
    };
    let Some(n) = v.as_i64() else {
        return Some(300);
    };
    if n <= 0 {
        return None;
    }
    Some(clamp_notify_interval(n))
}

pub fn notify_reset_day_from_config(cfg: Option<&Value>) -> bool {
    cfg.and_then(|c| c.get("notify_reset_day"))
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

pub fn notify_reset_days_before_from_config(cfg: Option<&Value>) -> i64 {
    cfg.and_then(|c| c.get("notify_reset_days_before"))
        .and_then(|v| v.as_i64())
        .map(|n| n.clamp(0, 6))
        .unwrap_or(3)
}

pub fn notify_reset_hours_before_from_config(cfg: Option<&Value>) -> i64 {
    cfg.and_then(|c| c.get("notify_reset_hours_before"))
        .and_then(|v| v.as_i64())
        .map(|n| n.clamp(0, 24))
        .unwrap_or(12)
}

pub fn notify_maintenance_from_config(cfg: Option<&Value>) -> bool {
    cfg.and_then(|c| c.get("notify_maintenance"))
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

pub fn world_filter_from_config(cfg: Option<&Value>) -> Option<HashSet<String>> {
    let arr = cfg?.get("worlds")?.as_array()?;
    let names: HashSet<String> = arr
        .iter()
        .filter_map(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if names.is_empty() {
        None
    } else {
        Some(names)
    }
}

/// Read `notification_sounds` from config.
/// Returns a map of kind name → value string (`"default"`, `"none"`, or a file path).
pub fn notification_sounds_from_config(cfg: Option<&Value>) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Some(obj) = cfg
        .and_then(|c| c.get("notification_sounds"))
        .and_then(|v| v.as_object())
    else {
        return out;
    };
    for (k, v) in obj {
        if let Some(s) = v.as_str() {
            out.insert(k.clone(), s.to_string());
        }
    }
    out
}

/// Read `notification_volume` from config (0–100 integer, default 100).
/// Returns a clamped f32 in 0.0–1.0 range.
pub fn notification_volume_from_config(cfg: Option<&Value>) -> f32 {
    let raw = cfg
        .and_then(|c| c.get("notification_volume"))
        .and_then(|v| v.as_i64())
        .unwrap_or(100);
    (raw.clamp(0, 100) as f32) / 100.0
}
