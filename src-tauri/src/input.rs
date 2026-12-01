//! Global klavye / mouse takibi.
//!
//! Gizlilik notu: hangi tuşa basıldığı hiçbir yere yazılmaz ve arayüze
//! gönderilmez. Arayüze giden tek bilgi "sol el / sağ el tuşa bastı",
//! "mouse şurada" ve "mouse tuşu basılı" bilgisidir.

use std::{
    collections::HashSet,
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};

use device_query::{DeviceQuery, DeviceState, Keycode};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::{refresh_visibility, tray_items, AppState};

/// Arayüzün dinlediği olayın adı.
pub const EVENT: &str = "cat-input";

/// Saniyede ~60 kez durum sorgulanır.
const POLL: Duration = Duration::from_millis(16);
/// Tam ekran denetimi ve menüdeki sayaç satırının yenilenme aralığı.
const SLOW_TICK: Duration = Duration::from_secs(2);
/// Sayaçların diske yazılma aralığı.
const STATS_SAVE: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Device {
    Keyboard,
    Mouse,
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct CatInput {
    /// En son kullanılan aygıt.
    device: Device,
    /// Klavyenin sol / sağ yarısında basılı tuş var mı.
    left_held: bool,
    right_held: bool,
    /// Her yeni tuş basışında artan sayaçlar (arayüz farkı "vuruş" sayar).
    left_taps: u32,
    right_taps: u32,
    /// Herhangi bir mouse tuşu basılı mı.
    mouse_down: bool,
    /// İmlecin bulunduğu ekrana göre 0..1 arası konumu.
    x: f64,
    y: f64,
    /// İmlecin kedi penceresine göre konumu: 0..1 pencerenin içi, dışarıda
    /// negatif ya da 1'den büyük. Kedi bununla imlece bakar ve onu kovalar.
    cx: Option<f64>,
    cy: Option<f64>,
}

/// Takip döngüsünü ayrı bir iş parçacığında başlatır.
pub fn spawn(app: AppHandle) {
    thread::spawn(move || run(app));
}

fn run(app: AppHandle) {
    // macOS'ta Erişilebilirlik izni verilene kadar `None` döner; Linux'ta
    // X sunucusuna bağlanılamazsa `None` döner. İzin gelene kadar bekle.
    let device = loop {
        match DeviceState::checked_new() {
            Some(d) => break d,
            None => {
                eprintln!(
                    "Girdi takibi başlatılamadı (macOS: Sistem Ayarları > Gizlilik ve \
                     Güvenlik > Erişilebilirlik izni gerekli). Tekrar deneniyor..."
                );
                thread::sleep(Duration::from_secs(3));
            }
        }
    };

    let mut state = CatInput {
        device: Device::Keyboard,
        left_held: false,
        right_held: false,
        left_taps: 0,
        right_taps: 0,
        mouse_down: false,
        x: 0.5,
        y: 0.5,
        cx: None,
        cy: None,
    };
    let mut prev_keys: HashSet<Keycode> = HashSet::new();
    let first_mouse = device.get_mouse();
    let mut prev_coords = first_mouse.coords;
    let mut prev_buttons = first_mouse.button_pressed;

    let shared = app.state::<AppState>();
    let mut last_slow_tick = Instant::now();
    let mut last_stats_save = Instant::now();
    let mut stats_dirty = false;
    let mut stats_text = String::new();

    loop {
        thread::sleep(POLL);
        let mut next = state.clone();

        // --- Klavye ---
        let keys: HashSet<Keycode> = device.get_keys().into_iter().collect();
        let new_keys = keys.difference(&prev_keys).count() as u64;
        for key in keys.difference(&prev_keys) {
            next.device = Device::Keyboard;
            if is_left_hand(key) {
                next.left_taps = next.left_taps.wrapping_add(1);
            } else {
                next.right_taps = next.right_taps.wrapping_add(1);
            }
        }
        next.left_held = keys.iter().any(is_left_hand);
        next.right_held = keys.iter().any(|k| !is_left_hand(k));
        prev_keys = keys;

        // --- Mouse ---
        let mouse = device.get_mouse();
        next.mouse_down = mouse.button_pressed.iter().any(|pressed| *pressed);
        let moved = mouse.coords != prev_coords;
        let travelled = f64::from(mouse.coords.0 - prev_coords.0)
            .hypot(f64::from(mouse.coords.1 - prev_coords.1));
        prev_coords = mouse.coords;
        // Yeni basılan her mouse tuşu bir tık sayılır.
        let new_clicks = mouse
            .button_pressed
            .iter()
            .enumerate()
            .filter(|(i, pressed)| **pressed && !prev_buttons.get(*i).copied().unwrap_or(false))
            .count() as u64;
        prev_buttons = mouse.button_pressed;

        // --- Sayaç ---
        if new_keys > 0 || new_clicks > 0 || moved {
            let mut stats = shared.stats.lock().unwrap();
            stats.keys += new_keys;
            stats.clicks += new_clicks;
            stats.pixels += travelled;
            stats_dirty = true;
        }

        if moved || (next.mouse_down && !state.mouse_down) {
            next.device = Device::Mouse;
        }
        if moved {
            if let Some(cursor) = cursor_info(&app) {
                next.x = cursor.screen.0;
                next.y = cursor.screen.1;
                next.cx = cursor.window.map(|w| w.0);
                next.cy = cursor.window.map(|w| w.1);
            }
        }

        // --- İmleç kedinin üstünde mi (kedi o zaman tıklanabilir olur) ---
        let hover = over_cat(next.cx, next.cy);
        if shared.hover.swap(hover, Ordering::Relaxed) != hover {
            refresh_visibility(&app);
        }

        if next != state {
            state = next;
            // Pencere henüz hazır değilse ya da kapanıyorsa hata yok sayılır.
            let _ = app.emit(EVENT, &state);
        }

        // --- Seyrek işler: tam ekran denetimi, sayaç satırı, kayıt ---
        if last_slow_tick.elapsed() >= SLOW_TICK {
            last_slow_tick = Instant::now();

            let fullscreen = other_app_fullscreen();
            if shared.fullscreen.swap(fullscreen, Ordering::Relaxed) != fullscreen {
                refresh_visibility(&app);
            }

            // Menü çağrısı ana iş parçacığını beklediği için kilitler önce bırakılır.
            let lang = shared.lang();
            let text = {
                let mut stats = shared.stats.lock().unwrap();
                stats.roll_over();
                if stats_dirty && last_stats_save.elapsed() >= STATS_SAVE {
                    stats.save(&app);
                    stats_dirty = false;
                    last_stats_save = Instant::now();
                }
                stats.summary(lang)
            };
            // Sürüklenerek taşınan kedinin yeni konumunu diske yaz.
            if shared.position_dirty.swap(false, Ordering::Relaxed) {
                shared.settings.lock().unwrap().save(&app);
            }
            if text != stats_text {
                if let Some(stats_item) = tray_items(&shared, |items| items.stats.clone()) {
                    let _ = stats_item.set_text(&text);
                }
                stats_text = text;
            }
        }
    }
}

/// İmleç kedinin gövdesinin üstünde mi?
///
/// `cx`, `cy`: imlecin pencereye göre 0..1 konumu. Bölge, 320x240'lık sahnede
/// kedinin kafası (elips) ile gövdesidir (dikdörtgen); masa, klavye ve
/// pencerenin boş köşeleri dışarıda kalır ki oralardaki tıklamalar alttaki
/// pencereye geçmeye devam etsin. (Ölçüler ui/cat.js içindeki HEAD ile uyumlu.)
fn over_cat(cx: Option<f64>, cy: Option<f64>) -> bool {
    let (Some(cx), Some(cy)) = (cx, cy) else {
        return false;
    };
    let (x, y) = (cx * 320.0, cy * 240.0);
    let in_head = ((x - 134.0) / 80.0).powi(2) + ((y - 90.0) / 62.0).powi(2) < 1.0;
    let in_body = (62.0..=206.0).contains(&x) && (120.0..=168.0).contains(&y);
    in_head || in_body
}

/// Başka bir uygulama tam ekranda mı (oyun, video, sunum)?
///
/// Windows'un bildirim sistemi için tuttuğu durumu sorar: tam ekran uygulama,
/// tam ekran Direct3D oyunu ya da sunum modu varsa `true`.
#[cfg(target_os = "windows")]
fn other_app_fullscreen() -> bool {
    #[link(name = "shell32")]
    extern "system" {
        fn SHQueryUserNotificationState(state: *mut i32) -> i32;
    }
    const QUNS_BUSY: i32 = 2;
    const QUNS_RUNNING_D3D_FULL_SCREEN: i32 = 3;
    const QUNS_PRESENTATION_MODE: i32 = 4;

    let mut state: i32 = 0;
    // SAFETY: işlev yalnızca verilen geçerli işaretçiye bir tam sayı yazar.
    let result = unsafe { SHQueryUserNotificationState(&mut state) };
    result >= 0
        && matches!(
            state,
            QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
        )
}

/// macOS ve Linux'ta tam ekran algılama henüz yok; kedi hep görünür kalır.
#[cfg(not(target_os = "windows"))]
fn other_app_fullscreen() -> bool {
    false
}

struct CursorInfo {
    /// İmlecin, üzerinde bulunduğu ekrana göre 0..1 arası konumu.
    screen: (f64, f64),
    /// İmlecin kedi penceresine göre konumu (pencere bulunamazsa `None`).
    window: Option<(f64, f64)>,
}

fn cursor_info(app: &AppHandle) -> Option<CursorInfo> {
    // Küçük titremeler gereksiz olay üretmesin diye yuvarla.
    let round = |v: f64| (v * 500.0).round() / 500.0;

    let pos = app.cursor_position().ok()?;
    let monitor = app.monitor_from_point(pos.x, pos.y).ok()??;
    let origin = monitor.position();
    let size = monitor.size();
    if size.width == 0 || size.height == 0 {
        return None;
    }
    let x = (pos.x - origin.x as f64) / size.width as f64;
    let y = (pos.y - origin.y as f64) / size.height as f64;

    let window = app.get_webview_window("main").and_then(|window| {
        let origin = window.inner_position().ok()?;
        let size = window.inner_size().ok()?;
        if size.width == 0 || size.height == 0 {
            return None;
        }
        Some((
            round((pos.x - origin.x as f64) / size.width as f64),
            round((pos.y - origin.y as f64) / size.height as f64),
        ))
    });

    Some(CursorInfo {
        screen: (round(x.clamp(0.0, 1.0)), round(y.clamp(0.0, 1.0))),
        window,
    })
}

/// Tuş, (ABD dizilimine göre) klavyenin sol yarısında mı?
fn is_left_hand(key: &Keycode) -> bool {
    use Keycode::*;
    matches!(
        key,
        Escape
            | Grave
            | Tab
            | CapsLock
            | LShift
            | LControl
            | LAlt
            | LOption
            | LMeta
            | Command
            | Key1
            | Key2
            | Key3
            | Key4
            | Key5
            | Q
            | W
            | E
            | R
            | T
            | A
            | S
            | D
            | F
            | G
            | Z
            | X
            | C
            | V
            | B
            | F1
            | F2
            | F3
            | F4
            | F5
            | F6
    )
}
