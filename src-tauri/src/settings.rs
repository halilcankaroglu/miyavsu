//! Kullanıcı ayarları: ayar klasöründeki `settings.json` dosyasında saklanır.

use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

/// Seçenek grupları: her değerin kimliği arayüzdeki CSS sınıflarıyla eşleşir
/// (`skin-tabby`, `desk-wood`, `acc-glasses` gibi).
pub const SKINS: [&str; 3] = ["scottish", "tabby", "british"];
pub const SIZES: [&str; 3] = ["small", "medium", "large"];
pub const DESKS: [&str; 4] = ["wood", "light", "gamer", "pastel"];
pub const GENDERS: [&str; 2] = ["male", "female"];
pub const ACCESSORIES: [&str; 7] = [
    "none",
    "bowtie",
    "glasses",
    "headphones",
    "braids",
    "sidebraid",
    "cap",
];

/// Aksesuar bu cinsiyette seçilebilir mi? Örgüler yalnızca kızlarda, ters
/// şapka yalnızca erkeklerde vardır; diğerleri ikisinde de.
pub fn accessory_allowed(gender: &str, accessory: &str) -> bool {
    match accessory {
        "braids" | "sidebraid" => gender == "female",
        "cap" => gender == "male",
        _ => true,
    }
}

/// Verilen cinsiyette seçilebilen aksesuarlar, menüdeki sırayla.
pub fn accessories_for(gender: &str) -> Vec<&'static str> {
    ACCESSORIES
        .into_iter()
        .filter(|accessory| accessory_allowed(gender, accessory))
        .collect()
}
pub const LANGUAGES: [&str; 3] = ["auto", "tr", "en"];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub skin: String,
    /// "female" ise kedi kirpikli çizilir.
    pub gender: String,
    pub size: String,
    pub desk: String,
    pub accessory: String,
    /// "auto" sistem dilini izler; "tr" ve "en" dili sabitler.
    pub language: String,
    /// Yılbaşında bere, yazın güneş gözlüğü gibi mevsimlik sürprizler.
    pub seasonal: bool,
    pub sound: bool,
    /// Başka bir uygulama tam ekrandayken kediyi gizle.
    pub hide_fullscreen: bool,
    pub break_reminder: bool,
    pub update_check: bool,
    /// Pencerenin sol üst köşesi (fiziksel piksel). `None` ise sağ alt köşe.
    pub position: Option<(i32, i32)>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            skin: "scottish".into(),
            gender: "male".into(),
            size: "medium".into(),
            desk: "wood".into(),
            accessory: "none".into(),
            language: "auto".into(),
            seasonal: true,
            sound: false,
            hide_fullscreen: true,
            break_reminder: true,
            update_check: true,
            position: None,
        }
    }
}

impl Settings {
    /// Kedi penceresinin ölçeği.
    pub fn scale(&self) -> f64 {
        Self::scale_of(&self.size)
    }

    /// Bir boyut adının ölçeği.
    pub fn scale_of(size: &str) -> f64 {
        match size {
            "small" => 0.75,
            "large" => 1.35,
            _ => 1.0,
        }
    }

    /// Dosya elle bozulmuşsa tanınmayan değerleri varsayılana çeker.
    fn sanitized(mut self) -> Self {
        let defaults = Settings::default();
        if !SKINS.contains(&self.skin.as_str()) {
            self.skin = defaults.skin;
        }
        if !GENDERS.contains(&self.gender.as_str()) {
            self.gender = defaults.gender;
        }
        if !SIZES.contains(&self.size.as_str()) {
            self.size = defaults.size;
        }
        if !DESKS.contains(&self.desk.as_str()) {
            self.desk = defaults.desk;
        }
        if !ACCESSORIES.contains(&self.accessory.as_str())
            || !accessory_allowed(&self.gender, &self.accessory)
        {
            self.accessory = defaults.accessory;
        }
        if !LANGUAGES.contains(&self.language.as_str()) {
            self.language = defaults.language;
        }
        self
    }

    pub fn load(app: &AppHandle) -> Self {
        if let Some(text) = config_file(app, "settings.json").and_then(|p| fs::read_to_string(p).ok())
        {
            match serde_json::from_str::<Settings>(&text) {
                Ok(settings) => return settings.sanitized(),
                Err(err) => eprintln!("settings.json okunamadı, varsayılanlar kullanılıyor: {err}"),
            }
        }
        // 0.1 sürümü yalnızca kedi seçimini `skin.txt` içinde tutuyordu.
        let mut settings = Settings::default();
        if let Some(skin) = config_file(app, "skin.txt").and_then(|p| fs::read_to_string(p).ok()) {
            settings.skin = skin.trim().to_string();
        }
        settings.sanitized()
    }

    pub fn save(&self, app: &AppHandle) {
        match serde_json::to_string_pretty(self) {
            Ok(text) => write_config_file(app, "settings.json", &text),
            Err(err) => eprintln!("Ayarlar yazılamadı: {err}"),
        }
    }
}

/// Uygulamanın ayar klasöründeki bir dosyanın yolu.
pub fn config_file(app: &AppHandle, name: &str) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join(name))
}

pub fn write_config_file(app: &AppHandle, name: &str, contents: &str) {
    let Some(path) = config_file(app, name) else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Err(err) = fs::write(&path, contents) {
        eprintln!("Ayar kaydedilemedi ({}): {err}", path.display());
    }
}
