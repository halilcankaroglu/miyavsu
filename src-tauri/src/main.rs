// Windows'ta release derlemesinde konsol penceresi açılmasın.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod input;

use std::{fs, path::PathBuf, thread};

use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
    App, AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// Seçilebilir kediler: (kimlik, menüde görünen ad).
/// Kimlikler arayüzdeki `skin-<kimlik>` CSS sınıflarıyla eşleşir.
const SKINS: [(&str, &str); 3] = [
    ("scottish", "Behlül (Beyaz Scottish)"),
    ("tabby", "Odin (Sarı Tekir)"),
    ("british", "Ares (Gri British)"),
];
const DEFAULT_SKIN: &str = "scottish";

/// Kedinin ekran kenarından uzaklığı (mantıksal piksel).
const MARGIN: f64 = 24.0;
/// tauri.conf.json içindeki pencere boyutu (mantıksal piksel).
const WINDOW_SIZE: (f64, f64) = (320.0, 240.0);

/// Otomatik başlatma seçeneğinin menüdeki adı.
const AUTOSTART_LABEL: &str = if cfg!(target_os = "windows") {
    "Windows başlangıcında aç"
} else {
    "Oturum açılışında başlat"
};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_skin])
        .setup(|app| {
            // macOS: Dock'ta simge gösterme, yalnızca menü çubuğunda dur.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let window = app
                .get_webview_window("main")
                .expect("'main' penceresi tauri.conf.json içinde tanımlı olmalı");

            // Tıklamalar kedinin içinden alttaki uygulamaya geçsin.
            window.set_ignore_cursor_events(true)?;
            place_bottom_right(&window);

            enable_autostart_on_first_run(app.handle());
            build_tray(app, window)?;
            input::spawn(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("uygulama başlatılamadı")
        .run(|_app, event| {
            // Hakkında penceresi kapatılınca uygulama kapanmasın; çıkış
            // yalnızca tepsi menüsündeki "Çıkış" ile olur (o zaman kod Some'dır).
            if let tauri::RunEvent::ExitRequested { api, code, .. } = event {
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}

/// Seçili kediyi döndürür; arayüz açılışta bunu sorar.
#[tauri::command]
fn get_skin(app: AppHandle) -> String {
    load_skin(&app)
}

/// Uygulamanın ayar klasöründeki bir dosyanın yolu.
fn config_file(app: &AppHandle, name: &str) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join(name))
}

fn write_config_file(app: &AppHandle, name: &str, contents: &str) {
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

fn load_skin(app: &AppHandle) -> String {
    config_file(app, "skin.txt")
        .and_then(|path| fs::read_to_string(path).ok())
        .map(|text| text.trim().to_string())
        .filter(|saved| SKINS.iter().any(|(id, _)| id == saved))
        .unwrap_or_else(|| DEFAULT_SKIN.to_string())
}

/// İlk çalıştırmada otomatik başlatmayı açar. Kullanıcı sonradan menüden
/// kapatırsa tekrar açılmasın diye bir işaret dosyası bırakılır.
fn enable_autostart_on_first_run(app: &AppHandle) {
    // Geliştirme derlemesi kendini başlangıca eklemesin.
    if cfg!(debug_assertions) {
        return;
    }
    const MARKER: &str = "autostart-initialized";
    let already_done = config_file(app, MARKER).is_some_and(|path| path.exists());
    if already_done {
        return;
    }
    if let Err(err) = app.autolaunch().enable() {
        eprintln!("Otomatik başlatma açılamadı: {err}");
    }
    write_config_file(app, MARKER, "1");
}

/// Pencereyi bulunduğu ekranın sağ alt köşesine yerleştirir.
fn place_bottom_right(window: &WebviewWindow) {
    let Ok(Some(monitor)) = window.current_monitor() else {
        return;
    };
    let scale = monitor.scale_factor();
    // Linux'ta pencere henüz ekrana çizilmeden boyutu 0 döner; o durumda
    // yapılandırmadaki boyut kullanılır.
    let (width, height) = match window.outer_size() {
        Ok(size) if size.width > 0 && size.height > 0 => (size.width as i32, size.height as i32),
        _ => (
            (WINDOW_SIZE.0 * scale) as i32,
            (WINDOW_SIZE.1 * scale) as i32,
        ),
    };
    let margin = (MARGIN * scale) as i32;
    let area = monitor.work_area();
    let x = area.position.x + area.size.width as i32 - width - margin;
    let y = area.position.y + area.size.height as i32 - height - margin;
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

/// "Hakkında" penceresini açar (zaten açıksa öne getirir).
fn show_about(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("about") {
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    // Windows'ta olay işleyicisinin içinden pencere oluşturmak kilitlenmeye
    // yol açtığı için pencere ayrı bir iş parçacığında oluşturulur.
    let app = app.clone();
    thread::spawn(move || {
        let result = WebviewWindowBuilder::new(&app, "about", WebviewUrl::App("about.html".into()))
            .title("Miyavsu Hakkında")
            .inner_size(340.0, 400.0)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .center()
            .build();
        if let Err(err) = result {
            eprintln!("Hakkında penceresi açılamadı: {err}");
        }
    });
}

/// Sistem tepsisi simgesi: pencere tıklamaları geçirdiği için
/// uygulamayı kapatmanın ve kediyi taşımanın yolu burası.
fn build_tray(app: &App, window: WebviewWindow) -> tauri::Result<()> {
    let current = load_skin(app.handle());
    let mut skin_items = Vec::new();
    for (id, label) in SKINS {
        let checked = id == current;
        skin_items.push(CheckMenuItem::with_id(
            app,
            id,
            label,
            true,
            checked,
            None::<&str>,
        )?);
    }
    let skin_refs: Vec<&dyn tauri::menu::IsMenuItem<_>> =
        skin_items.iter().map(|item| item as _).collect();
    let skin_menu = Submenu::with_items(app, "Kedi", true, &skin_refs)?;

    let move_item = CheckMenuItem::with_id(
        app,
        "move",
        "Kediyi taşı (sürükle)",
        true,
        false,
        None::<&str>,
    )?;
    let corner_item = MenuItem::with_id(app, "corner", "Sağ alt köşeye al", true, None::<&str>)?;
    let autostart_on = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart_item = CheckMenuItem::with_id(
        app,
        "autostart",
        AUTOSTART_LABEL,
        true,
        autostart_on,
        None::<&str>,
    )?;
    let about_item = MenuItem::with_id(app, "about", "Hakkında", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Çıkış", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &skin_menu,
            &PredefinedMenuItem::separator(app)?,
            &move_item,
            &corner_item,
            &autostart_item,
            &PredefinedMenuItem::separator(app)?,
            &about_item,
            &quit_item,
        ],
    )?;

    let mut tray = TrayIconBuilder::new()
        .tooltip("Miyavsu")
        .menu(&menu)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "move" => {
                // İşaretliyken pencere tıklamaları yakalar ve sürüklenebilir.
                let moving = move_item.is_checked().unwrap_or(false);
                let _ = window.set_ignore_cursor_events(!moving);
            }
            "corner" => place_bottom_right(&window),
            "autostart" => {
                let wanted = autostart_item.is_checked().unwrap_or(false);
                let manager = app.autolaunch();
                let result = if wanted {
                    manager.enable()
                } else {
                    manager.disable()
                };
                if let Err(err) = result {
                    eprintln!("Otomatik başlatma ayarı değiştirilemedi: {err}");
                    // İşaret, gerçek durumu göstersin.
                    let _ = autostart_item.set_checked(manager.is_enabled().unwrap_or(false));
                }
            }
            "about" => show_about(app),
            "quit" => app.exit(0),
            id if SKINS.iter().any(|(skin, _)| *skin == id) => {
                // Yalnızca seçilen kedi işaretli kalsın.
                for item in &skin_items {
                    let _ = item.set_checked(item.id().as_ref() == id);
                }
                write_config_file(app, "skin.txt", id);
                let _ = app.emit("cat-skin", id);
            }
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
