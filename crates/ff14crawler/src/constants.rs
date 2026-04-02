//! Shared constants, regional maps, and tuning knobs.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

pub static LODESTONE_LOCALE_URLS: LazyLock<HashMap<&'static str, &'static str>> =
    LazyLock::new(|| {
        HashMap::from([
            (
                "jp",
                "https://jp.finalfantasyxiv.com/lodestone/worldstatus/",
            ),
            (
                "na",
                "https://na.finalfantasyxiv.com/lodestone/worldstatus/",
            ),
            (
                "eu",
                "https://eu.finalfantasyxiv.com/lodestone/worldstatus/",
            ),
            (
                "de",
                "https://de.finalfantasyxiv.com/lodestone/worldstatus/",
            ),
            (
                "fr",
                "https://fr.finalfantasyxiv.com/lodestone/worldstatus/",
            ),
        ])
    });

pub const DEFAULT_LODESTONE_URL: &str = "https://jp.finalfantasyxiv.com/lodestone/worldstatus/";

pub static DC_REGION_MAP: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        ("Elemental", "Japan"),
        ("Gaia", "Japan"),
        ("Mana", "Japan"),
        ("Meteor", "Japan"),
        ("Aether", "North America"),
        ("Crystal", "North America"),
        ("Dynamis", "North America"),
        ("Primal", "North America"),
        ("Chaos", "Europe"),
        ("Light", "Europe"),
        ("Shadow", "Europe"),
        ("Materia", "Oceania"),
    ])
});

pub static REGION_LABEL_JA: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        ("Japan", "日本"),
        ("North America", "北米"),
        ("Europe", "欧州"),
        ("Oceania", "オセアニア"),
    ])
});

pub static CONGESTED_LABELS: LazyLock<HashSet<&'static str>> =
    LazyLock::new(|| HashSet::from(["混雑", "Congested", "Überfüllt", "Encombré"]));

pub const DC_TRAVEL_CONGESTED_COUNT_DEFAULT: i64 = 3;

pub const INTERVAL_SEC_MIN: i64 = 1;
pub const INTERVAL_SEC_MAX: i64 = 86400;
pub const DEFAULT_INTERVAL_SEC: i64 = 5;

pub const NOTIFY_INTERVAL_SEC_MIN: i64 = 1;

pub const LODESTONE_HTTP_RETRY_MAX: u32 = 5;
pub const LODESTONE_HTTP_RETRY_DELAY_SEC: f64 = 2.0;
pub const LODESTONE_HTTP_RETRY_DELAY_CAP_SEC: f64 = 60.0;

pub const RESET_DAY_WEEKDAY: u32 = 1; // Tuesday (chrono: Mon=0)
pub const RESET_HOUR_UTC: u32 = 8;

pub const LODESTONENEWS_MAINTENANCE_URL: &str =
    "https://lodestonenews.com/news/maintenance?locale=na";
pub const MAINTENANCE_FETCH_INTERVAL_SEC: u64 = 3600;
pub const MAINTENANCE_ALL_WORLDS_PATTERN: &str = "All Worlds";

pub const NOTIFY_CHANGE_BODY_SOFT_MAX: usize = 1400;
