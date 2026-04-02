//! Lodestone world-status HTML parsers using CSS selectors.

use std::collections::HashMap;

use scraper::{Html, Selector};

/// World name -> (category label, can_create_character)
pub type WorldSnapshot = HashMap<String, (String, bool)>;

/// Data-center with its worlds (for list-worlds / dc-congestion).
#[derive(Clone, serde::Serialize)]
pub struct DcGroup {
    pub name: String,
    pub worlds: Vec<WorldEntry>,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldEntry {
    pub name: String,
    pub category: String,
    pub can_create: bool,
}

pub fn parse_world_statuses(html: &str) -> WorldSnapshot {
    let document = Html::parse_document(html);
    let sel_dc = Selector::parse("ul.world-dcgroup > li.world-dcgroup__item").unwrap();
    let sel_item = Selector::parse("div.world-list__item").unwrap();
    let sel_name = Selector::parse("div.world-list__world_name > p").unwrap();
    let sel_cat = Selector::parse("div.world-list__world_category > p").unwrap();
    let sel_icon = Selector::parse("div.world-list__create_character > i").unwrap();

    let mut out = WorldSnapshot::new();
    for dc_el in document.select(&sel_dc) {
        for item in dc_el.select(&sel_item) {
            let Some(name) = item
                .select(&sel_name)
                .next()
                .map(|e| e.text().collect::<String>().trim().to_string())
            else {
                continue;
            };
            let Some(cat) = item
                .select(&sel_cat)
                .next()
                .map(|e| e.text().collect::<String>().trim().to_string())
            else {
                continue;
            };
            let Some(icon) = item.select(&sel_icon).next() else {
                continue;
            };
            let can_create = icon.value().classes().any(|c| c == "world-ic__available");
            out.insert(name, (cat, can_create));
        }
    }
    out
}

pub fn parse_world_statuses_by_dc(html: &str) -> Vec<DcGroup> {
    let document = Html::parse_document(html);
    let sel_dc = Selector::parse("ul.world-dcgroup > li.world-dcgroup__item").unwrap();
    let sel_header = Selector::parse("h2.world-dcgroup__header").unwrap();
    let sel_item = Selector::parse("div.world-list__item").unwrap();
    let sel_name = Selector::parse("div.world-list__world_name > p").unwrap();
    let sel_cat = Selector::parse("div.world-list__world_category > p").unwrap();
    let sel_icon = Selector::parse("div.world-list__create_character > i").unwrap();

    let mut groups = Vec::new();
    for dc_el in document.select(&sel_dc) {
        let Some(header) = dc_el.select(&sel_header).next() else {
            continue;
        };
        let dc_name = header.text().collect::<String>().trim().to_string();
        let mut worlds = Vec::new();
        for item in dc_el.select(&sel_item) {
            let Some(name) = item
                .select(&sel_name)
                .next()
                .map(|e| e.text().collect::<String>().trim().to_string())
            else {
                continue;
            };
            let Some(cat) = item
                .select(&sel_cat)
                .next()
                .map(|e| e.text().collect::<String>().trim().to_string())
            else {
                continue;
            };
            let Some(icon) = item.select(&sel_icon).next() else {
                continue;
            };
            let can_create = icon.value().classes().any(|c| c == "world-ic__available");
            worlds.push(WorldEntry {
                name,
                category: cat,
                can_create,
            });
        }
        if !worlds.is_empty() {
            groups.push(DcGroup {
                name: dc_name,
                worlds,
            });
        }
    }
    groups
}
