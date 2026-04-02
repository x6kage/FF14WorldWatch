//! DC Travel congestion analysis and notification helpers.

use std::collections::HashMap;

use crate::constants::{CONGESTED_LABELS, DC_REGION_MAP, REGION_LABEL_JA};
use crate::messages::msg;
use crate::parse::DcGroup;

pub fn category_is_congested(category: &str) -> bool {
    let t = category.trim();
    if t.is_empty() {
        return false;
    }
    if CONGESTED_LABELS.contains(t) {
        return true;
    }
    CONGESTED_LABELS.iter().any(|label| t.contains(label))
}

pub fn material_change(prev: i64, new: i64, threshold: i64) -> bool {
    if prev == new {
        return false;
    }
    prev >= threshold || new >= threshold
}

pub fn congested_counts_by_dc(dc_list: &[DcGroup]) -> HashMap<String, i64> {
    let mut out = HashMap::new();
    for dc in dc_list {
        let n = dc
            .worlds
            .iter()
            .filter(|w| category_is_congested(&w.category))
            .count() as i64;
        out.insert(dc.name.clone(), n);
    }
    out
}

fn dc_region_tag(dc: &str, locale: &str) -> String {
    let region = DC_REGION_MAP.get(dc).copied().unwrap_or("");
    let label = if locale == "ja" {
        REGION_LABEL_JA.get(region).copied().unwrap_or(region)
    } else {
        region
    };
    if label.is_empty() {
        String::new()
    } else {
        format!(" ({label})")
    }
}

fn fmt(s: &str, vars: &[(&str, &str)]) -> String {
    let mut out = s.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

pub fn dc_travel_delta_body(locale: &str, changes: &[(String, i64, i64)]) -> String {
    let tpl = msg("dc_travel_delta_line", locale);
    changes
        .iter()
        .map(|(dc, prev, curr)| {
            fmt(
                &tpl,
                &[
                    ("dc", dc),
                    ("tag", &dc_region_tag(dc, locale)),
                    ("prev", &prev.to_string()),
                    ("curr", &curr.to_string()),
                ],
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn dc_travel_repeat_body(locale: &str, at_risk: &HashMap<String, i64>) -> String {
    let head = msg("dc_travel_repeat_head", locale);
    let tpl = msg("dc_travel_line", locale);
    let lines: Vec<String> = at_risk
        .iter()
        .map(|(dc, count)| {
            fmt(
                &tpl,
                &[
                    ("dc", dc),
                    ("tag", &dc_region_tag(dc, locale)),
                    ("count", &count.to_string()),
                ],
            )
        })
        .collect();
    format!("{head}\n{}", lines.join("\n"))
}
