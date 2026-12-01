//! Menü metinleri: sistem dili Türkçe ise Türkçe, değilse İngilizce.

#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    Tr,
    En,
}

impl Lang {
    /// Sistem dili.
    pub fn detect() -> Self {
        match sys_locale::get_locale() {
            Some(locale) if locale.to_lowercase().starts_with("tr") => Lang::Tr,
            _ => Lang::En,
        }
    }

    /// Ayarlardaki dil seçimine göre dil: "tr", "en" ya da sistem dili ("auto").
    pub fn from_setting(setting: &str) -> Self {
        match setting {
            "tr" => Lang::Tr,
            "en" => Lang::En,
            _ => Lang::detect(),
        }
    }

    /// Arayüze gönderilen dil kodu.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Tr => "tr",
            Lang::En => "en",
        }
    }

    /// `key` için metin. Bilinmeyen anahtar, hata ayıklamada görünsün diye
    /// olduğu gibi döner.
    pub fn t(self, key: &'static str) -> &'static str {
        let (tr, en) = match key {
            "menu.cat" => ("Kedi", "Cat"),
            "skin:scottish" => ("Behlül (Beyaz Scottish)", "Behlül (White Scottish)"),
            "skin:tabby" => ("Odin (Sarı Tekir)", "Odin (Orange Tabby)"),
            "skin:british" => ("Ares (Gri British)", "Ares (Grey British)"),
            "gender:male" => ("Erkek", "Boy"),
            "gender:female" => ("Kız", "Girl"),
            "menu.size" => ("Boyut", "Size"),
            "size:small" => ("Küçük", "Small"),
            "size:medium" => ("Orta", "Medium"),
            "size:large" => ("Büyük", "Large"),
            "menu.desk" => ("Masa", "Desk"),
            "desk:wood" => ("Ahşap", "Wood"),
            "desk:light" => ("Açık", "Light"),
            "desk:gamer" => ("Oyuncu", "Gamer"),
            "desk:pastel" => ("Pastel", "Pastel"),
            "menu.accessory" => ("Aksesuar", "Accessory"),
            "acc:none" => ("Yok", "None"),
            "acc:bowtie" => ("Papyon", "Bow tie"),
            "acc:glasses" => ("Gözlük", "Glasses"),
            "acc:headphones" => ("Kulaklık", "Headphones"),
            "acc:braids" => ("İki örgü", "Twin braids"),
            "acc:sidebraid" => ("Yan örgü", "Side braid"),
            "acc:cap" => ("Ters şapka", "Backwards cap"),
            // Dil menüsü, dili bilmeyen biri de bulabilsin diye iki dilde yazılır.
            "menu.language" => ("Dil / Language", "Dil / Language"),
            "lang:auto" => ("Sistem dili", "System language"),
            "lang:tr" => ("Türkçe", "Türkçe"),
            "lang:en" => ("English", "English"),
            "opt:seasonal" => ("Mevsimlik sürprizler", "Seasonal surprises"),
            "menu.settings" => ("Ayarlar", "Settings"),
            "opt:fullscreen" => ("Tam ekranda gizle", "Hide in full screen"),
            "opt:sound" => ("Ses", "Sound"),
            "opt:break" => ("Mola hatırlatması", "Break reminder"),
            "opt:update" => ("Güncellemeleri denetle", "Check for updates"),
            "autostart" => {
                if cfg!(target_os = "windows") {
                    ("Windows başlangıcında aç", "Start with Windows")
                } else {
                    ("Oturum açılışında başlat", "Start at login")
                }
            }
            "move" => ("Kediyi taşı (sürükle)", "Move the cat (drag)"),
            "corner" => ("Sağ alt köşeye al", "Send to bottom-right corner"),
            "hide" => ("Kediyi gizle", "Hide the cat"),
            "about" => ("Hakkında", "About"),
            "about.title" => ("Miyavsu Hakkında", "About Miyavsu"),
            "quit" => ("Çıkış", "Quit"),
            "update.current" => ("Sürüm", "Version"),
            "update.available" => ("Yeni sürümü indir:", "Download new version:"),
            "stats.today" => ("Bugün", "Today"),
            "stats.keys" => ("tuş", "keys"),
            "stats.clicks" => ("tık", "clicks"),
            _ => (key, key),
        };
        match self {
            Lang::Tr => tr,
            Lang::En => en,
        }
    }

    /// Binlik ayraçlı tam sayı: Türkçede 4.213, İngilizcede 4,213.
    pub fn number(self, value: u64) -> String {
        let separator = if self == Lang::Tr { '.' } else { ',' };
        let digits = value.to_string();
        let mut out = String::new();
        for (i, ch) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                out.push(separator);
            }
            out.push(ch);
        }
        out
    }

    /// Ondalıklı sayı: Türkçede 1,2, İngilizcede 1.2.
    pub fn decimal(self, value: f64) -> String {
        let text = format!("{value:.1}");
        if self == Lang::Tr {
            text.replace('.', ",")
        } else {
            text
        }
    }
}
