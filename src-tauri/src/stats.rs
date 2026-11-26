//! Günlük eğlencelik sayaç: kaç tuş, kaç tık, mouse ile kaç metre.
//! Yalnızca sayılar tutulur; hangi tuşa basıldığı hiçbir yere yazılmaz.

use std::fs;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::{
    i18n::Lang,
    settings::{config_file, write_config_file},
};

/// Piksel -> metre çevrimi için varsayılan ekran yoğunluğu (inç başına piksel).
const PIXELS_PER_INCH: f64 = 96.0;
const METERS_PER_INCH: f64 = 0.0254;

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    /// Sayıların ait olduğu gün (yerel saatle, YYYY-AA-GG).
    date: String,
    pub keys: u64,
    pub clicks: u64,
    pub pixels: f64,
}

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

impl Stats {
    pub fn load(app: &AppHandle) -> Self {
        let saved = config_file(app, "stats.json")
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str::<Stats>(&text).ok())
            .unwrap_or_default();
        let mut stats = saved;
        stats.roll_over();
        stats
    }

    pub fn save(&self, app: &AppHandle) {
        if let Ok(text) = serde_json::to_string(self) {
            write_config_file(app, "stats.json", &text);
        }
    }

    /// Gün değiştiyse sayaçları sıfırlar.
    pub fn roll_over(&mut self) {
        let today = today();
        if self.date != today {
            *self = Stats {
                date: today,
                ..Stats::default()
            };
        }
    }

    /// Tepsi menüsünde gösterilen satır: "Bugün: 4.213 tuş · 312 tık · 1,2 km".
    pub fn summary(&self, lang: Lang) -> String {
        let meters = self.pixels / PIXELS_PER_INCH * METERS_PER_INCH;
        let distance = if meters >= 1000.0 {
            format!("{} km", lang.decimal(meters / 1000.0))
        } else {
            format!("{} m", lang.number(meters.round() as u64))
        };
        format!(
            "{}: {} {} · {} {} · {}",
            lang.t("stats.today"),
            lang.number(self.keys),
            lang.t("stats.keys"),
            lang.number(self.clicks),
            lang.t("stats.clicks"),
            distance
        )
    }
}
