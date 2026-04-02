//! Maintenance schedule fetch and reminder logic via lodestonenews.com API.

use std::collections::HashSet;
use std::time::Instant;

use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};

use crate::constants::*;

#[derive(Clone)]
pub struct MaintenanceEntry {
    pub id: String,
    pub title: String,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

pub struct MaintenanceTracker {
    entries: Vec<MaintenanceEntry>,
    last_fetch: Option<Instant>,
    sent: HashSet<(String, String)>,
}

impl Default for MaintenanceTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl MaintenanceTracker {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            last_fetch: None,
            sent: HashSet::new(),
        }
    }

    pub fn needs_fetch(&self) -> bool {
        match self.last_fetch {
            None => true,
            Some(t) => t.elapsed().as_secs() >= MAINTENANCE_FETCH_INTERVAL_SEC,
        }
    }

    pub fn update_entries(&mut self, entries: Vec<MaintenanceEntry>) {
        self.entries = entries;
        self.last_fetch = Some(Instant::now());
    }

    pub fn already_sent(&self, id: &str, level: &str) -> bool {
        self.sent.contains(&(id.to_string(), level.to_string()))
    }

    pub fn mark_sent(&mut self, id: &str, level: &str) {
        self.sent.insert((id.to_string(), level.to_string()));
    }
}

pub fn fetch_all_worlds_maintenance() -> Vec<MaintenanceEntry> {
    let resp = match reqwest::blocking::get(LODESTONENEWS_MAINTENANCE_URL) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("FF14 World Watch: maintenance fetch failed: {e}");
            return Vec::new();
        }
    };
    let items: Vec<serde_json::Value> = match resp.json() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("FF14 World Watch: maintenance JSON parse failed: {e}");
            return Vec::new();
        }
    };

    let now = Utc::now();
    let mut results = Vec::new();
    for item in &items {
        let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("");
        if !title.contains(MAINTENANCE_ALL_WORLDS_PATTERN) {
            continue;
        }
        let raw_start = item.get("start").and_then(|v| v.as_str()).unwrap_or("");
        let raw_end = item.get("end").and_then(|v| v.as_str()).unwrap_or("");
        let Ok(start) = DateTime::parse_from_rfc3339(&raw_start.replace('Z', "+00:00")) else {
            continue;
        };
        let Ok(end) = DateTime::parse_from_rfc3339(&raw_end.replace('Z', "+00:00")) else {
            continue;
        };
        let start = start.with_timezone(&Utc);
        let end = end.with_timezone(&Utc);
        if start <= now {
            continue;
        }
        results.push(MaintenanceEntry {
            id: item
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            title: title.to_string(),
            start,
            end,
        });
    }
    results
}

fn monday_of_week(d: NaiveDate) -> NaiveDate {
    d - chrono::Duration::days(d.weekday().num_days_from_monday() as i64)
}

pub fn compute_due_reminders(tracker: &MaintenanceTracker) -> Vec<(MaintenanceEntry, String)> {
    let now = Utc::now();
    let today = now.date_naive();
    let past_8 = now.hour() >= 8;
    let mut due = Vec::new();

    for entry in &tracker.entries {
        if entry.start <= now {
            continue;
        }
        let maint_monday = monday_of_week(entry.start.date_naive());
        if today >= maint_monday && past_8 && !tracker.already_sent(&entry.id, "week") {
            due.push((entry.clone(), "week".into()));
        }
        let days3 = (entry.start - chrono::Duration::days(3)).date_naive();
        if today >= days3 && past_8 && !tracker.already_sent(&entry.id, "3day") {
            due.push((entry.clone(), "3day".into()));
        }
        let days1 = (entry.start - chrono::Duration::days(1)).date_naive();
        if today >= days1 && past_8 && !tracker.already_sent(&entry.id, "1day") {
            due.push((entry.clone(), "1day".into()));
        }
    }
    due
}
