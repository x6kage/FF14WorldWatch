//! FF14 Lodestone world-status crawler library.
//!
//! Pure logic and data: no UI/notification dependency. Consumers provide
//! a [`NotifyFn`] callback to receive notification events.

pub mod config;
pub mod constants;
pub mod dc_congestion;
pub mod http;
pub mod maintenance;
pub mod messages;
pub mod parse;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use chrono::{Datelike, Timelike, Utc};

use crate::config::*;
use crate::constants::*;
use crate::dc_congestion::*;
use crate::maintenance::*;
use crate::messages::*;
use crate::parse::{parse_world_statuses, parse_world_statuses_by_dc, WorldSnapshot};

/// Notification category, used by consumers to select per-type sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NotifyKind {
    StatusChange,
    DcCongestion,
    Reset,
    Maintenance,
}

impl NotifyKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StatusChange => "status_change",
            Self::DcCongestion => "dc_congestion",
            Self::Reset => "reset",
            Self::Maintenance => "maintenance",
        }
    }

    pub const ALL: [NotifyKind; 4] = [
        Self::StatusChange,
        Self::DcCongestion,
        Self::Reset,
        Self::Maintenance,
    ];
}

/// Notification callback: `(kind, title, body, persistent)`.
pub type NotifyFn = Box<dyn Fn(NotifyKind, &str, &str, bool) + Send + 'static>;

/// Shared DC congestion counts persisted across crawler restarts so that
/// a settings-save restart does not re-fire notifications for unchanged state.
pub type SharedDcCounts = Arc<Mutex<Option<HashMap<String, i64>>>>;

// -----------------------------------------------------------------------
// Public handle
// -----------------------------------------------------------------------

const MAX_STEP: Duration = Duration::from_secs(5);

pub struct CrawlerHandle {
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}

impl CrawlerHandle {
    /// Signal the crawler to stop (non-blocking).
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        self.thread.take();
    }

    /// Signal stop and block until the thread exits (for CLI).
    pub fn stop_and_wait(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

impl Drop for CrawlerHandle {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

pub fn spawn_crawler(
    watch_config_path: PathBuf,
    notify: NotifyFn,
    shared_dc_counts: SharedDcCounts,
    is_restart: bool,
) -> CrawlerHandle {
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    let thread = thread::spawn(move || {
        run_crawler(
            watch_config_path,
            notify,
            stop2,
            shared_dc_counts,
            is_restart,
        );
    });
    CrawlerHandle {
        stop,
        thread: Some(thread),
    }
}

// -----------------------------------------------------------------------
// Internal crawler state
// -----------------------------------------------------------------------

struct Crawler {
    stop: Arc<AtomicBool>,
    notify: NotifyFn,
    interval_sec: i64,
    notify_open_interval_sec: i64,
    lodestone_url: String,
    world_filter: Option<HashSet<String>>,
    locale: String,
    persistent: bool,
    suppress_first_poll: bool,
    shared_dc_counts: SharedDcCounts,

    dc_congestion_dcs: Option<HashSet<String>>,
    dc_congestion_min: i64,
    dc_congestion_repeat_sec: Option<i64>,
    last_congested_counts: Option<HashMap<String, i64>>,
    last_dc_repeat_mono: Option<Instant>,

    startup_stagger: bool,
    last_emit_mono: Option<Instant>,

    notify_reset_day: bool,
    notify_reset_days_before: i64,
    notify_reset_hours_before: i64,
    last_reset_day_notified: Option<chrono::NaiveDate>,
    last_reset_days_before_notified: Option<chrono::NaiveDate>,
    last_reset_countdown_notified: Option<chrono::NaiveDate>,

    notify_maintenance: bool,
    maint_tracker: MaintenanceTracker,

    last_snapshot: Option<WorldSnapshot>,
    last_open_notify_mono: Option<Instant>,
    open_repeat_armed: bool,
    in_maintenance: bool,
}

fn run_crawler(
    watch_config_path: PathBuf,
    notify: NotifyFn,
    stop: Arc<AtomicBool>,
    shared_dc_counts: SharedDcCounts,
    is_restart: bool,
) {
    let cfg_data = std::fs::read_to_string(&watch_config_path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
    let cfg = cfg_data.as_ref();

    let interval = interval_sec_from_config(cfg).unwrap_or(DEFAULT_INTERVAL_SEC);
    let lodestone_url =
        resolve_lodestone_url(cfg).unwrap_or_else(|| DEFAULT_LODESTONE_URL.to_string());

    let inherited_counts = shared_dc_counts.lock().ok().and_then(|g| g.clone());
    let dc_repeat_sec = dc_congestion_repeat_interval_from_config(cfg);

    let initial_dc_repeat_mono = if is_restart {
        dc_repeat_sec.map(|_| Instant::now())
    } else {
        None
    };

    let mut c = Crawler {
        stop,
        notify,
        interval_sec: interval,
        notify_open_interval_sec: notify_open_interval_from_config(cfg, interval),
        lodestone_url,
        world_filter: world_filter_from_config(cfg),
        locale: resolve_notification_locale(cfg, None),
        persistent: notification_persistent_from_config(cfg),
        suppress_first_poll: is_restart,
        shared_dc_counts,
        dc_congestion_dcs: dc_congestion_dcs_from_config(cfg),
        dc_congestion_min: dc_congestion_min_worlds_from_config(cfg),
        dc_congestion_repeat_sec: dc_repeat_sec,
        last_congested_counts: inherited_counts,
        last_dc_repeat_mono: initial_dc_repeat_mono,
        startup_stagger: true,
        last_emit_mono: None,
        notify_reset_day: notify_reset_day_from_config(cfg),
        notify_reset_days_before: notify_reset_days_before_from_config(cfg),
        notify_reset_hours_before: notify_reset_hours_before_from_config(cfg),
        last_reset_day_notified: None,
        last_reset_days_before_notified: None,
        last_reset_countdown_notified: None,
        notify_maintenance: notify_maintenance_from_config(cfg),
        maint_tracker: MaintenanceTracker::new(),
        last_snapshot: None,
        last_open_notify_mono: None,
        open_repeat_armed: false,
        in_maintenance: false,
    };

    if let Some(ref wf) = c.world_filter {
        eprintln!(
            "FF14 World Watch: watching {} world(s): {}",
            wf.len(),
            sorted_join(wf)
        );
    }

    loop {
        if c.stop.load(Ordering::SeqCst) {
            break;
        }
        c.poll_once();
        if !c.suppress_first_poll {
            c.startup_stagger = false;
        }
        c.suppress_first_poll = false;
        c.wait_until_next_poll();
    }
    eprintln!("FF14 World Watch: crawler stopped");
}

fn sorted_join(set: &HashSet<String>) -> String {
    let mut v: Vec<&str> = set.iter().map(|s| s.as_str()).collect();
    v.sort();
    v.join(", ")
}

// -----------------------------------------------------------------------
// Crawler methods
// -----------------------------------------------------------------------

impl Crawler {
    fn emit(&mut self, kind: NotifyKind, title: &str, body: &str) {
        if self.stop.load(Ordering::SeqCst) || self.suppress_first_poll {
            return;
        }
        if self.startup_stagger {
            const COOLDOWN: Duration = Duration::from_secs(3);
            if let Some(prev) = self.last_emit_mono {
                let elapsed = prev.elapsed();
                if elapsed < COOLDOWN {
                    std::thread::sleep(COOLDOWN - elapsed);
                }
            }
            self.last_emit_mono = Some(Instant::now());
        }
        (self.notify)(kind, title, body, self.persistent);
    }

    fn poll_once(&mut self) {
        let html = match http::lodestone_get(&self.lodestone_url, 60) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("FF14 World Watch: poll error: {e}");
                return;
            }
        };

        let full_snap = parse_world_statuses(&html);
        if full_snap.is_empty() {
            self.handle_empty_poll();
            return;
        }

        self.handle_maintenance_recovery(&full_snap);
        self.check_reset_day();
        self.check_maintenance_reminders();

        let new_snap = if let Some(ref wf) = self.world_filter {
            full_snap
                .iter()
                .filter(|(k, _)| wf.contains(k.as_str()))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        } else {
            full_snap
        };

        self.process_snapshot(new_snap);

        if self.dc_congestion_dcs.is_some() {
            self.check_dc_congestion(&html);
        }
    }

    fn handle_empty_poll(&mut self) {
        if self.in_maintenance {
            return;
        }
        self.in_maintenance = true;
        let title = maintenance_title(&self.locale);
        let body = maintenance_body(&self.locale);
        self.emit(NotifyKind::Maintenance, &title, &body);
    }

    fn handle_maintenance_recovery(&mut self, snap: &WorldSnapshot) {
        if !self.in_maintenance {
            return;
        }
        self.in_maintenance = false;
        let title = maintenance_recovered_title(&self.locale);
        let body = maintenance_recovered_body(&self.locale, snap.len());
        self.emit(NotifyKind::Maintenance, &title, &body);
    }

    fn check_reset_day(&mut self) {
        let now = Utc::now();
        let today = now.date_naive();
        let loc = self.locale.clone();

        let d = self.notify_reset_days_before;
        if d > 0 && self.last_reset_days_before_notified != Some(today) {
            let target = (RESET_DAY_WEEKDAY as i64 - d).rem_euclid(7) as u32;
            if now.weekday().num_days_from_monday() == target {
                self.last_reset_days_before_notified = Some(today);
                let title = reset_days_before_title(&loc, d);
                let body = reset_days_before_body(&loc, d);
                self.emit(NotifyKind::Reset, &title, &body);
            }
        }

        if now.weekday().num_days_from_monday() != RESET_DAY_WEEKDAY {
            return;
        }

        if self.notify_reset_day && self.last_reset_day_notified != Some(today) {
            self.last_reset_day_notified = Some(today);
            let title = reset_day_title(&loc);
            let body = reset_day_body(&loc);
            self.emit(NotifyKind::Reset, &title, &body);
        }

        let n = self.notify_reset_hours_before;
        if n > 0 && self.last_reset_countdown_notified != Some(today) {
            let reset_hour = RESET_HOUR_UTC;
            let current_hour = now.hour();
            let countdown_start = reset_hour.saturating_sub(n as u32);
            if current_hour >= countdown_start && current_hour < reset_hour {
                self.last_reset_countdown_notified = Some(today);
                let title = reset_countdown_title(&loc, n);
                let body = reset_countdown_body(&loc, n);
                self.emit(NotifyKind::Reset, &title, &body);
            }
        }
    }

    fn check_maintenance_reminders(&mut self) {
        if !self.notify_maintenance {
            return;
        }
        if self.maint_tracker.needs_fetch() {
            let entries = fetch_all_worlds_maintenance();
            if !entries.is_empty() {
                eprintln!(
                    "FF14 World Watch: {} upcoming maintenance entries",
                    entries.len()
                );
            }
            self.maint_tracker.update_entries(entries);
        }
        let due = compute_due_reminders(&self.maint_tracker);
        let loc = self.locale.clone();
        for (entry, level) in &due {
            let start_str = entry.start.format("%Y-%m-%d %H:%M UTC").to_string();
            let end_str = entry.end.format("%Y-%m-%d %H:%M UTC").to_string();
            self.emit(
                NotifyKind::Maintenance,
                &maint_reminder_title(&loc, level),
                &maint_reminder_body(&loc, &entry.title, &start_str, &end_str),
            );
            self.maint_tracker.mark_sent(&entry.id, level);
        }
    }

    fn check_dc_congestion(&mut self, html: &str) {
        let Some(ref watched) = self.dc_congestion_dcs else {
            return;
        };
        let dc_list = parse_world_statuses_by_dc(html);
        let all_counts = congested_counts_by_dc(&dc_list);
        let new_counts: HashMap<String, i64> = watched
            .iter()
            .map(|dc| (dc.clone(), *all_counts.get(dc.as_str()).unwrap_or(&0)))
            .collect();
        let th = self.dc_congestion_min;

        let first_poll = self.last_congested_counts.is_none();
        let old = self.last_congested_counts.take().unwrap_or_default();

        if first_poll {
            let at_risk: Vec<(String, i64, i64)> = new_counts
                .iter()
                .filter(|(_, &n)| n >= th)
                .map(|(dc, &n)| (dc.clone(), 0, n))
                .collect();
            self.last_congested_counts = Some(new_counts);
            self.save_dc_counts();
            if !at_risk.is_empty() {
                let title = dc_congestion_title(&self.locale);
                let body = dc_travel_delta_body(&self.locale, &at_risk);
                self.emit(NotifyKind::DcCongestion, &title, &body);
                self.last_dc_repeat_mono = Some(Instant::now());
            }
            return;
        }

        let mut changes: Vec<(String, i64, i64)> = Vec::new();
        for dc in watched {
            let a = *old.get(dc).unwrap_or(&0);
            let b = *new_counts.get(dc).unwrap_or(&0);
            if a != b && material_change(a, b, th) {
                changes.push((dc.clone(), a, b));
            }
        }
        self.last_congested_counts = Some(new_counts.clone());
        self.save_dc_counts();

        if !new_counts.values().any(|&n| n >= th) {
            self.last_dc_repeat_mono = None;
        }

        if !changes.is_empty() {
            let title = dc_congestion_title(&self.locale);
            let body = dc_travel_delta_body(&self.locale, &changes);
            self.emit(NotifyKind::DcCongestion, &title, &body);
            self.last_dc_repeat_mono = Some(Instant::now());
        }
    }

    fn maybe_dc_repeat(&mut self) {
        let Some(gap) = self.dc_congestion_repeat_sec else {
            return;
        };
        let Some(ref watched) = self.dc_congestion_dcs else {
            return;
        };
        let Some(ref counts) = self.last_congested_counts else {
            return;
        };
        let th = self.dc_congestion_min;
        let at_risk: HashMap<String, i64> = counts
            .iter()
            .filter(|(dc, &n)| watched.contains(dc.as_str()) && n >= th)
            .map(|(dc, &n)| (dc.clone(), n))
            .collect();
        if at_risk.is_empty() {
            return;
        }
        let base = match self.last_dc_repeat_mono {
            Some(t) => t,
            None => {
                self.last_dc_repeat_mono = Some(Instant::now());
                return;
            }
        };
        if base.elapsed().as_secs() < gap as u64 {
            return;
        }
        let title = dc_congestion_repeat_title(&self.locale);
        let body = dc_travel_repeat_body(&self.locale, &at_risk);
        self.emit(NotifyKind::DcCongestion, &title, &body);
        self.last_dc_repeat_mono = Some(Instant::now());
    }

    fn notify_open_watched(&mut self, snap: &WorldSnapshot, throttle: bool) -> Vec<String> {
        let Some(ref wf) = self.world_filter else {
            return Vec::new();
        };
        let mut open: Vec<String> = wf
            .iter()
            .filter(|n| snap.get(n.as_str()).is_some_and(|(_, ok)| *ok))
            .cloned()
            .collect();
        open.sort();
        if open.is_empty() {
            self.last_open_notify_mono = None;
            return Vec::new();
        }
        if throttle {
            if let Some(last) = self.last_open_notify_mono {
                if last.elapsed().as_secs() < self.notify_open_interval_sec as u64 {
                    return Vec::new();
                }
            }
        }
        self.last_open_notify_mono = Some(Instant::now());
        let body = open
            .iter()
            .map(|n| block_open_steady(&self.locale, n))
            .collect::<Vec<_>>()
            .join("\n\n");
        let title = title_open_repeat(&self.locale);
        self.emit(NotifyKind::StatusChange, &title, &body);
        open
    }

    fn process_snapshot(&mut self, new_snap: WorldSnapshot) {
        if self.last_snapshot.is_none() {
            if let Some(ref wf) = self.world_filter {
                let open: Vec<&str> = wf
                    .iter()
                    .filter(|n| new_snap.get(n.as_str()).is_some_and(|(_, ok)| *ok))
                    .map(|s| s.as_str())
                    .collect();
                if !open.is_empty() {
                    self.open_repeat_armed = true;
                    self.last_open_notify_mono = Some(Instant::now());
                }
            }
            self.last_snapshot = Some(new_snap);
            return;
        }

        let old = self.last_snapshot.as_ref().unwrap();
        let all_names: HashSet<&String> = old.keys().chain(new_snap.keys()).collect();
        let mut blocks: Vec<String> = Vec::new();

        let mut sorted_names: Vec<&&String> = all_names.iter().collect();
        sorted_names.sort();

        for name in sorted_names {
            let o = old.get(name.as_str());
            let n = new_snap.get(name.as_str());
            if o == n {
                continue;
            }
            if !relevant_change(o, n) {
                continue;
            }
            blocks.push(notify_change_block(&self.locale, name, o, n));
        }

        self.last_snapshot = Some(new_snap.clone());

        if !blocks.is_empty() {
            let title = title_change(&self.locale);
            let body = truncate_notify_change_body(&self.locale, &blocks);
            self.emit(NotifyKind::StatusChange, &title, &body);
            self.open_repeat_armed = true;
            self.last_open_notify_mono = Some(Instant::now());
        } else if self.open_repeat_armed {
            let opened = self.notify_open_watched(&new_snap, true);
            if !opened.is_empty() {
                eprintln!(
                    "FF14 World Watch: repeat notify (creation open): {}",
                    opened.join(", ")
                );
            }
        }
    }

    fn wait_until_next_poll(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(self.interval_sec as u64);

        loop {
            if self.stop.load(Ordering::SeqCst) {
                break;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }

            let mut step = remaining;

            let open_interim = self.notify_open_interval_sec < self.interval_sec
                && self.world_filter.is_some()
                && self.last_snapshot.is_some();
            if open_interim {
                step = step.min(Duration::from_secs(self.notify_open_interval_sec as u64));
            }

            if let Some(hint) = self.dc_repeat_hint(remaining) {
                step = step.min(hint);
            }

            step = step
                .max(Duration::from_millis(50))
                .min(remaining)
                .min(MAX_STEP);
            thread::sleep(step);

            if self.stop.load(Ordering::SeqCst) || Instant::now() >= deadline {
                break;
            }

            if open_interim {
                if let Some(ref snap) = self.last_snapshot.clone() {
                    let opened = self.notify_open_watched(snap, true);
                    if !opened.is_empty() {
                        eprintln!(
                            "FF14 World Watch: interim notify (creation open): {}",
                            opened.join(", ")
                        );
                    }
                }
            }
            self.maybe_dc_repeat();
        }
    }

    fn save_dc_counts(&self) {
        if let Ok(mut g) = self.shared_dc_counts.lock() {
            *g = self.last_congested_counts.clone();
        }
    }

    fn dc_repeat_hint(&self, remaining: Duration) -> Option<Duration> {
        let gap = self.dc_congestion_repeat_sec? as u64;
        let watched = self.dc_congestion_dcs.as_ref()?;
        let counts = self.last_congested_counts.as_ref()?;
        let th = self.dc_congestion_min;
        if !counts
            .iter()
            .any(|(dc, &n)| watched.contains(dc) && n >= th)
        {
            return None;
        }
        let base = self.last_dc_repeat_mono?;
        let elapsed = base.elapsed().as_secs();
        if elapsed >= gap {
            Some(Duration::from_millis(50))
        } else {
            Some(Duration::from_secs(gap - elapsed).min(remaining))
        }
    }
}
