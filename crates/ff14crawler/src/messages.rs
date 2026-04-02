//! i18n message dictionary and notification message builders.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::constants::NOTIFY_CHANGE_BODY_SOFT_MAX;

type MsgTable = HashMap<&'static str, HashMap<&'static str, &'static str>>;

static MSGS: LazyLock<MsgTable> = LazyLock::new(|| {
    let mut m = HashMap::new();
    let e = |ja: &'static str, en: &'static str| HashMap::from([("ja", ja), ("en", en)]);

    m.insert("creation_short_open", e("可能", "available"));
    m.insert("creation_short_blocked", e("不可", "blocked"));
    m.insert(
        "creation_line_open",
        e("キャラクター作成：可能", "Character creation: available"),
    );
    m.insert(
        "creation_line_blocked",
        e("キャラクター作成：不可", "Character creation: blocked"),
    );
    m.insert(
        "title_open_repeat",
        e(
            "FF14 World Watch — キャラクター作成可能",
            "FF14 World Watch — Character Creation Available",
        ),
    );
    m.insert(
        "title_change",
        e(
            "FF14 World Watch — 状態の変化",
            "FF14 World Watch — Status Change",
        ),
    );
    m.insert("world_prefix", e("ワールド：", "World: "));
    m.insert("category_prefix", e("種別：", "Category: "));
    m.insert(
        "block_open_steady",
        e(
            "キャラクター作成：可能 / {w}{name}",
            "Character creation: available / {w}{name}",
        ),
    );
    m.insert(
        "change_new_world",
        e(
            "{w}（新規）\n{creation}\n{cat}",
            "{w}(new)\n{creation}\n{cat}",
        ),
    );
    m.insert(
        "change_removed",
        e(
            "{w}\n※ロドストの一覧から消えました\n直前：{creation} / {cat}",
            "{w}\n(removed from Lodestone list)\nWas: {creation} / {cat}",
        ),
    );
    m.insert(
        "change_creation",
        e(
            "{w}\nキャラクター作成：{a} → {b}\n{cat}",
            "{w}\nCharacter creation: {a} → {b}\n{cat}",
        ),
    );
    m.insert(
        "change_category",
        e("種別：{old} → {new}", "Category: {old} → {new}"),
    );
    m.insert("truncated", e("（他 {n} ワールド省略）", "(…and {n} more)"));
    m.insert(
        "maintenance_title",
        e(
            "全ワールド停止中（メンテナンス）",
            "All Worlds Offline (Maintenance)",
        ),
    );
    m.insert("maintenance_body", e("Lodestone のワールド状況ページからワールド情報を取得できません。メンテナンス中の可能性があります。", "No world data available from the Lodestone world status page. The servers may be undergoing maintenance."));
    m.insert(
        "maintenance_recovered_title",
        e(
            "メンテナンス終了 — ワールド復帰",
            "Maintenance Ended — Worlds Are Back",
        ),
    );
    m.insert(
        "maintenance_recovered_body",
        e(
            "Lodestone に {n} ワールドが表示されています。サーバーが復帰しました。",
            "{n} worlds are now listed on Lodestone. Servers are back online.",
        ),
    );
    m.insert(
        "dc_congestion_title",
        e("DCトラベル制限の可能性", "DC Travel May Be Restricted"),
    );
    m.insert(
        "dc_congestion_repeat_title",
        e("DCトラベル混雑", "DC Travel Congestion"),
    );
    m.insert("dc_travel_line", e("{dc}{tag}: 現在DCトラベル制限がかかっている可能性があります（混雑ワールド数: {count}）", "{dc}{tag}: DC Travel may currently be restricted (congested worlds: {count})"));
    m.insert("dc_travel_delta_line", e("{dc}{tag}: 現在DCトラベル制限がかかっている可能性があります（混雑ワールド数: {prev} → {curr}）", "{dc}{tag}: DC Travel may currently be restricted (congested worlds: {prev} → {curr})"));
    m.insert(
        "dc_travel_repeat_head",
        e(
            "引き続きDCトラベル制限中の可能性があります。",
            "DC Travel restrictions may still be in effect.",
        ),
    );
    m.insert(
        "reset_day_title",
        e(
            "FF14 World Watch — 本日リセット日",
            "FF14 World Watch — Reset Day Today",
        ),
    );
    m.insert("reset_day_body", e("本日は火曜日、週間リセット日です。リセットは 17:00 JST (08:00 UTC) に実行されます。", "Today is Tuesday — weekly reset day. Reset occurs at 08:00 UTC (17:00 JST / midnight PST)."));
    m.insert(
        "reset_days_before_title",
        e(
            "FF14 World Watch — リセットまであと{n}日",
            "FF14 World Watch — {n} Day(s) Until Reset",
        ),
    );
    m.insert(
        "reset_days_before_body",
        e(
            "週間リセット日（火曜 17:00 JST / 08:00 UTC）まであと{n}日です。",
            "Weekly reset day (Tuesday 08:00 UTC / 17:00 JST) is {n} day(s) away.",
        ),
    );
    m.insert(
        "reset_countdown_title",
        e(
            "FF14 World Watch — リセットまであと{n}時間",
            "FF14 World Watch — {n}h Until Reset",
        ),
    );
    m.insert("reset_countdown_body", e("週間リセットまであと約{n}時間です（17:00 JST / 08:00 UTC）。混雑や DC トラベル制限が発生しやすくなります。", "Weekly reset is approximately {n} hour(s) away (08:00 UTC / 17:00 JST). Expect higher congestion after reset."));
    m.insert(
        "maint_week_title",
        e(
            "FF14 World Watch — 今週メンテナンスあり",
            "FF14 World Watch — Maintenance This Week",
        ),
    );
    m.insert(
        "maint_3day_title",
        e(
            "FF14 World Watch — メンテナンス3日前",
            "FF14 World Watch — Maintenance in 3 Days",
        ),
    );
    m.insert(
        "maint_1day_title",
        e(
            "FF14 World Watch — メンテナンス前日",
            "FF14 World Watch — Maintenance Tomorrow",
        ),
    );
    m.insert(
        "maint_body",
        e(
            "{title}\n開始: {start}\n終了: {end}",
            "{title}\nStart: {start}\nEnd: {end}",
        ),
    );
    m.insert(
        "http_retry",
        e(
            "通信エラーが発生しました。リトライします。（{detail} · 試行 {attempt}/{max}）",
            "Connection error, retrying. ({detail} · attempt {attempt}/{max})",
        ),
    );
    m
});

pub fn msg(key: &str, locale: &str) -> String {
    MSGS.get(key)
        .and_then(|e| e.get(locale).or_else(|| e.get("en")))
        .map(|s| s.to_string())
        .unwrap_or_else(|| key.to_string())
}

fn fmt(s: &str, vars: &[(&str, &str)]) -> String {
    let mut out = s.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

pub fn creation_short(locale: &str, can_create: bool) -> String {
    msg(
        if can_create {
            "creation_short_open"
        } else {
            "creation_short_blocked"
        },
        locale,
    )
}

pub fn creation_line(locale: &str, can_create: bool) -> String {
    msg(
        if can_create {
            "creation_line_open"
        } else {
            "creation_line_blocked"
        },
        locale,
    )
}

pub fn title_open_repeat(locale: &str) -> String {
    msg("title_open_repeat", locale)
}
pub fn title_change(locale: &str) -> String {
    msg("title_change", locale)
}
pub fn world_prefix(locale: &str) -> String {
    msg("world_prefix", locale)
}
pub fn category_prefix(locale: &str) -> String {
    msg("category_prefix", locale)
}

pub fn block_open_steady(locale: &str, name: &str) -> String {
    fmt(
        &msg("block_open_steady", locale),
        &[("w", &world_prefix(locale)), ("name", name)],
    )
}

/// Build a human-readable block describing a world status change.
pub fn notify_change_block(
    locale: &str,
    name: &str,
    old: Option<&(String, bool)>,
    new: Option<&(String, bool)>,
) -> String {
    let w = format!("{}{}", world_prefix(locale), name);
    match (old, new) {
        (None, Some(n)) => fmt(
            &msg("change_new_world", locale),
            &[
                ("w", &w),
                ("creation", &creation_line(locale, n.1)),
                ("cat", &format!("{}{}", category_prefix(locale), &n.0)),
            ],
        ),
        (Some(o), None) => fmt(
            &msg("change_removed", locale),
            &[
                ("w", &w),
                ("creation", &creation_line(locale, o.1)),
                ("cat", &format!("{}{}", category_prefix(locale), &o.0)),
            ],
        ),
        (Some(o), Some(n)) => {
            let a = creation_short(locale, o.1);
            let b = creation_short(locale, n.1);
            let cat_line = if o.0 == n.0 {
                format!("{}{}", category_prefix(locale), n.0)
            } else {
                fmt(
                    &msg("change_category", locale),
                    &[("old", &o.0), ("new", &n.0)],
                )
            };
            fmt(
                &msg("change_creation", locale),
                &[("w", &w), ("a", &a), ("b", &b), ("cat", &cat_line)],
            )
        }
        _ => w,
    }
}

pub fn truncate_notify_change_body(locale: &str, blocks: &[String]) -> String {
    let body = blocks.join("\n\n");
    if body.len() <= NOTIFY_CHANGE_BODY_SOFT_MAX {
        return body;
    }
    let max_blocks = 5;
    let head: Vec<&str> = blocks.iter().take(max_blocks).map(|s| s.as_str()).collect();
    let rest = blocks.len().saturating_sub(max_blocks);
    let more = fmt(&msg("truncated", locale), &[("n", &rest.to_string())]);
    format!("{}\n\n{more}", head.join("\n\n"))
}

pub fn maintenance_title(locale: &str) -> String {
    msg("maintenance_title", locale)
}
pub fn maintenance_body(locale: &str) -> String {
    msg("maintenance_body", locale)
}
pub fn maintenance_recovered_title(locale: &str) -> String {
    msg("maintenance_recovered_title", locale)
}

pub fn maintenance_recovered_body(locale: &str, n: usize) -> String {
    fmt(
        &msg("maintenance_recovered_body", locale),
        &[("n", &n.to_string())],
    )
}

pub fn dc_congestion_title(locale: &str) -> String {
    msg("dc_congestion_title", locale)
}
pub fn dc_congestion_repeat_title(locale: &str) -> String {
    msg("dc_congestion_repeat_title", locale)
}

pub fn maint_reminder_title(locale: &str, level: &str) -> String {
    let key = match level {
        "week" => "maint_week_title",
        "3day" => "maint_3day_title",
        "1day" => "maint_1day_title",
        _ => "maint_week_title",
    };
    msg(key, locale)
}

pub fn maint_reminder_body(locale: &str, title: &str, start: &str, end: &str) -> String {
    fmt(
        &msg("maint_body", locale),
        &[("title", title), ("start", start), ("end", end)],
    )
}

pub fn reset_day_title(locale: &str) -> String {
    msg("reset_day_title", locale)
}
pub fn reset_day_body(locale: &str) -> String {
    msg("reset_day_body", locale)
}

pub fn reset_days_before_title(locale: &str, n: i64) -> String {
    fmt(
        &msg("reset_days_before_title", locale),
        &[("n", &n.to_string())],
    )
}
pub fn reset_days_before_body(locale: &str, n: i64) -> String {
    fmt(
        &msg("reset_days_before_body", locale),
        &[("n", &n.to_string())],
    )
}
pub fn reset_countdown_title(locale: &str, n: i64) -> String {
    fmt(
        &msg("reset_countdown_title", locale),
        &[("n", &n.to_string())],
    )
}
pub fn reset_countdown_body(locale: &str, n: i64) -> String {
    fmt(
        &msg("reset_countdown_body", locale),
        &[("n", &n.to_string())],
    )
}

/// Only notify when the creation-available icon actually flips.
pub fn relevant_change(old: Option<&(String, bool)>, new: Option<&(String, bool)>) -> bool {
    match (old, new) {
        (None, Some(n)) => !n.1,
        (Some(o), None) => !o.1,
        (Some(o), Some(n)) => o.1 != n.1,
        _ => false,
    }
}
