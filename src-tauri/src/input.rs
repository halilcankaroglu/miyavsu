//! Global klavye / mouse takibi.
//!
//! Gizlilik notu: hangi tuşa basıldığı hiçbir yere yazılmaz ve arayüze
//! gönderilmez. Arayüze giden tek bilgi "sol el / sağ el tuşa bastı",
//! "mouse şurada" ve "mouse tuşu basılı" bilgisidir.

use std::{collections::HashSet, thread, time::Duration};

use device_query::{DeviceQuery, DeviceState, Keycode};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

/// Arayüzün dinlediği olayın adı.
pub const EVENT: &str = "cat-input";

/// Saniyede ~60 kez durum sorgulanır.
const POLL: Duration = Duration::from_millis(16);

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
    let mut prev_coords = device.get_mouse().coords;

    loop {
        thread::sleep(POLL);
        let mut next = state.clone();

        // --- Klavye ---
        let keys: HashSet<Keycode> = device.get_keys().into_iter().collect();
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
        prev_coords = mouse.coords;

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

        if next != state {
            state = next;
            // Pencere henüz hazır değilse ya da kapanıyorsa hata yok sayılır.
            let _ = app.emit(EVENT, &state);
        }
    }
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
