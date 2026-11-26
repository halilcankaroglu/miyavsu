// Windows'ta release derlemesinde konsol penceresi açılmasın.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod input;
mod settings;
mod stats;

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
};

use serde::Serialize;
use tauri::{
    menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
    App, AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, State, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, Wry,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_opener::OpenerExt;

use i18n::Lang;
use settings::{config_file, write_config_file, Settings};
use stats::Stats;

/// Kedinin ekran kenarından uzaklığı (mantıksal piksel).
const MARGIN: f64 = 24.0;
/// "Orta" boyutta pencere ölçüsü (mantıksal piksel); tauri.conf.json ile aynı.
const BASE_SIZE: (f64, f64) = (320.0, 240.0);
/// Yeni sürümlerin indirildiği sayfa.
const RELEASES_URL: &str = "https://github.com/halilcankaroglu/miyavsu/releases/latest";
/// Windows'ta WebView2'ye verilen ek argümanlar. Ses, kullanıcı pencereye hiç
/// tıklamadan çalabilsin diye otomatik oynatma kısıtı kaldırılır. Aynı veri
/// klasörünü paylaşan bütün pencerelerde aynı olmak ZORUNDADIR; bu yüzden
/// tauri.conf.json içindeki `additionalBrowserArgs` ile birebir aynı tutulmalı.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";

/// Uygulamanın paylaşılan durumu.
pub struct AppState {
    pub lang: Lang,
    pub settings: Mutex<Settings>,
    pub stats: Mutex<Stats>,
    /// Kullanıcı tepsi menüsünden "Kediyi gizle" dedi.
    pub user_hidden: AtomicBool,
    /// Başka bir uygulama tam ekranda çalışıyor.
    pub fullscreen: AtomicBool,
    /// "Kediyi taşı" açık: pencere tıklamaları yakalıyor.
    pub moving: AtomicBool,
    /// Arayüze en son bildirilen görünürlük.
    pub visible: AtomicBool,
    /// Başka iş parçacıklarından güncellenen menü satırları.
    pub tray: Mutex<Option<TrayItems>>,
}

pub struct TrayItems {
    pub stats: MenuItem<Wry>,
    pub update: MenuItem<Wry>,
}

/// Arayüze gönderilen ayarlar.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct UiSettings {
    #[serde(flatten)]
    settings: Settings,
    lang: &'static str,
    visible: bool,
}

fn ui_settings(state: &AppState) -> UiSettings {
    UiSettings {
        settings: state.settings.lock().unwrap().clone(),
        lang: state.lang.code(),
        visible: state.visible.load(Ordering::Relaxed),
    }
}

fn emit_settings(app: &AppHandle) {
    let state = app.state::<AppState>();
    let _ = app.emit("cat-settings", ui_settings(&state));
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            report_latest_version
        ])
        .setup(|app| {
            // macOS: Dock'ta simge gösterme, yalnızca menü çubuğunda dur.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle();
            let settings = Settings::load(handle);
            app.manage(AppState {
                lang: Lang::detect(),
                stats: Mutex::new(Stats::load(handle)),
                settings: Mutex::new(settings.clone()),
                user_hidden: AtomicBool::new(false),
                fullscreen: AtomicBool::new(false),
                moving: AtomicBool::new(false),
                visible: AtomicBool::new(true),
                tray: Mutex::new(None),
            });

            let window = app
                .get_webview_window("main")
                .expect("'main' penceresi tauri.conf.json içinde tanımlı olmalı");

            // Tıklamalar kedinin içinden alttaki uygulamaya geçsin.
            window.set_ignore_cursor_events(true)?;
            let _ = window.set_size(LogicalSize::new(
                BASE_SIZE.0 * settings.scale(),
                BASE_SIZE.1 * settings.scale(),
            ));
            restore_position(&window, &settings);

            enable_autostart_on_first_run(handle);
            build_tray(app, window)?;
            input::spawn(handle.clone());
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

/// Arayüz açılışta ayarları sorar.
#[tauri::command]
fn get_settings(state: State<AppState>) -> UiSettings {
    ui_settings(&state)
}

/// Arayüz GitHub'daki son sürümün etiketini (ör. "v0.3.0") bildirir; bu
/// sürümden yeniyse tepsi menüsündeki sürüm satırı indirme bağlantısına döner.
#[tauri::command]
fn report_latest_version(app: AppHandle, state: State<AppState>, tag: String) {
    let Ok(latest) = semver::Version::parse(tag.trim().trim_start_matches('v')) else {
        return;
    };
    if latest <= app.package_info().version {
        return;
    }
    if let Some(items) = state.tray.lock().unwrap().as_ref() {
        let text = format!("{} v{latest}", state.lang.t("update.available"));
        let _ = items.update.set_text(text);
        let _ = items.update.set_enabled(true);
    }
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

// ---------------------------------------------------------------------------
// Pencere: boyut, konum, görünürlük
// ---------------------------------------------------------------------------

/// Verilen ölçekte pencerenin fiziksel piksel boyutu.
fn window_size_px(window: &WebviewWindow, scale: f64) -> (i32, i32) {
    let factor = window.scale_factor().unwrap_or(1.0);
    (
        (BASE_SIZE.0 * scale * factor).round() as i32,
        (BASE_SIZE.1 * scale * factor).round() as i32,
    )
}

/// Pencereyi bulunduğu ekranın sağ alt köşesine yerleştirir.
fn place_bottom_right(window: &WebviewWindow, scale: f64) {
    let Ok(Some(monitor)) = window.current_monitor() else {
        return;
    };
    let (width, height) = window_size_px(window, scale);
    let margin = (MARGIN * monitor.scale_factor()) as i32;
    let area = monitor.work_area();
    let x = area.position.x + area.size.width as i32 - width - margin;
    let y = area.position.y + area.size.height as i32 - height - margin;
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

/// Kayıtlı konum hâlâ bir ekranın içindeyse oraya, değilse (ör. ikinci ekran
/// çıkarılmışsa) sağ alt köşeye yerleştirir.
fn restore_position(window: &WebviewWindow, settings: &Settings) {
    let scale = settings.scale();
    if let Some((x, y)) = settings.position {
        let (width, height) = window_size_px(window, scale);
        let center = (
            f64::from(x) + f64::from(width) / 2.0,
            f64::from(y) + f64::from(height) / 2.0,
        );
        if let Ok(Some(_)) = window.monitor_from_point(center.0, center.1) {
            let _ = window.set_position(PhysicalPosition::new(x, y));
            return;
        }
    }
    place_bottom_right(window, scale);
}

/// Boyutu değiştirir; kedi yerinden oynamasın diye pencerenin sağ alt köşesi
/// sabit tutulur. Pencerenin yeni konumunu döndürür.
fn resize_window(window: &WebviewWindow, old_scale: f64, new_scale: f64) -> Option<(i32, i32)> {
    let position = window.outer_position().ok()?;
    let (old_w, old_h) = window_size_px(window, old_scale);
    let (new_w, new_h) = window_size_px(window, new_scale);
    let x = position.x + old_w - new_w;
    let y = position.y + old_h - new_h;
    let _ = window.set_size(LogicalSize::new(
        BASE_SIZE.0 * new_scale,
        BASE_SIZE.1 * new_scale,
    ));
    let _ = window.set_position(PhysicalPosition::new(x, y));
    Some((x, y))
}

/// Pencerenin şu anki konumunu ayarlara yazar.
fn save_position(app: &AppHandle, window: &WebviewWindow) {
    let Ok(position) = window.outer_position() else {
        return;
    };
    let state = app.state::<AppState>();
    let mut settings = state.settings.lock().unwrap();
    settings.position = Some((position.x, position.y));
    settings.save(app);
}

/// Kedinin görünüp görünmeyeceğini hesaplar ve değiştiyse arayüze bildirir.
///
/// Gizlemek için pencere kapatılmaz; arayüz çizimi durdurur. Böylece kedi
/// geri gelirken çalışılan uygulamanın odağını çalmaz. Gizliyken pencere her
/// zaman tıklamaları geçirir.
pub fn refresh_visibility(app: &AppHandle) {
    let state = app.state::<AppState>();
    let hide_in_fullscreen = state.settings.lock().unwrap().hide_fullscreen;
    let visible = !state.user_hidden.load(Ordering::Relaxed)
        && !(hide_in_fullscreen && state.fullscreen.load(Ordering::Relaxed));

    if state.visible.swap(visible, Ordering::Relaxed) != visible {
        let _ = app.emit("cat-visible", visible);
    }
    if let Some(window) = app.get_webview_window("main") {
        let catch_clicks = visible && state.moving.load(Ordering::Relaxed);
        let _ = window.set_ignore_cursor_events(!catch_clicks);
    }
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
        let title = app.state::<AppState>().lang.t("about.title");
        let result = WebviewWindowBuilder::new(&app, "about", WebviewUrl::App("about.html".into()))
            .title(title)
            .inner_size(340.0, 400.0)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .additional_browser_args(BROWSER_ARGS)
            .center()
            .build();
        if let Err(err) = result {
            eprintln!("Hakkında penceresi açılamadı: {err}");
        }
    });
}

// ---------------------------------------------------------------------------
// Tepsi menüsü
// ---------------------------------------------------------------------------

/// Tek seçimli bir grup için işaretli menü satırları üretir.
/// Satır kimlikleri `grup:değer` biçimindedir (ör. `skin:tabby`).
fn radio_items(
    app: &App,
    lang: Lang,
    group: &'static str,
    values: &[&'static str],
    current: &str,
    all: &mut Vec<CheckMenuItem<Wry>>,
) -> tauri::Result<Vec<CheckMenuItem<Wry>>> {
    let mut items = Vec::new();
    for value in values {
        // Menü metinleri i18n tablosunda `grup:değer` anahtarıyla durur.
        let id: &'static str = Box::leak(format!("{group}:{value}").into_boxed_str());
        let item = CheckMenuItem::with_id(app, id, lang.t(id), true, *value == current, None::<&str>)?;
        all.push(item.clone());
        items.push(item);
    }
    Ok(items)
}

fn submenu(
    app: &App,
    title: &str,
    items: &[&dyn IsMenuItem<Wry>],
) -> tauri::Result<Submenu<Wry>> {
    Submenu::with_items(app, title, true, items)
}

fn as_refs(items: &[CheckMenuItem<Wry>]) -> Vec<&dyn IsMenuItem<Wry>> {
    items.iter().map(|item| item as _).collect()
}

/// Sistem tepsisi simgesi: pencere tıklamaları geçirdiği için bütün ayarlar
/// ve çıkış buradadır.
fn build_tray(app: &App, window: WebviewWindow) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let lang = state.lang;
    let t = |key: &'static str| lang.t(key);
    let settings = state.settings.lock().unwrap().clone();

    let check = |id: &'static str, checked: bool| {
        CheckMenuItem::with_id(app, id, t(id), true, checked, None::<&str>)
    };
    let separator = || PredefinedMenuItem::separator(app);

    // --- Tek seçimli gruplar ---
    let mut radios = Vec::new();
    let skins = radio_items(app, lang, "skin", &settings::SKINS, &settings.skin, &mut radios)?;
    let sizes = radio_items(app, lang, "size", &settings::SIZES, &settings.size, &mut radios)?;
    let desks = radio_items(app, lang, "desk", &settings::DESKS, &settings.desk, &mut radios)?;
    let accessories = radio_items(
        app,
        lang,
        "acc",
        &settings::ACCESSORIES,
        &settings.accessory,
        &mut radios,
    )?;

    // --- Aç/kapa seçenekleri ---
    let seasonal_item = check("opt:seasonal", settings.seasonal)?;
    let fullscreen_item = check("opt:fullscreen", settings.hide_fullscreen)?;
    let break_item = check("opt:break", settings.break_reminder)?;
    let sound_item = check("opt:sound", settings.sound)?;
    let update_check_item = check("opt:update", settings.update_check)?;
    let autostart_item = check("autostart", app.autolaunch().is_enabled().unwrap_or(false))?;
    let move_item = check("move", false)?;
    let hide_item = check("hide", false)?;
    let toggles = vec![
        seasonal_item.clone(),
        fullscreen_item.clone(),
        break_item.clone(),
        sound_item.clone(),
        update_check_item.clone(),
    ];

    // --- Düz satırlar ---
    let stats_text = state.stats.lock().unwrap().summary(lang);
    let stats_item = MenuItem::with_id(app, "stats", stats_text, false, None::<&str>)?;
    let version_text = format!("Miyavsu {}", app.package_info().version);
    let update_item = MenuItem::with_id(app, "update", version_text, false, None::<&str>)?;
    let corner_item = MenuItem::with_id(app, "corner", t("corner"), true, None::<&str>)?;
    let about_item = MenuItem::with_id(app, "about", t("about"), true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", t("quit"), true, None::<&str>)?;

    // --- Alt menüler ---
    let skin_menu = submenu(app, t("menu.cat"), &as_refs(&skins))?;
    let size_menu = submenu(app, t("menu.size"), &as_refs(&sizes))?;
    let desk_menu = submenu(app, t("menu.desk"), &as_refs(&desks))?;
    let mut accessory_refs = as_refs(&accessories);
    let accessory_separator = separator()?;
    accessory_refs.push(&accessory_separator);
    accessory_refs.push(&seasonal_item);
    let accessory_menu = submenu(app, t("menu.accessory"), &accessory_refs)?;
    let settings_menu = submenu(
        app,
        t("menu.settings"),
        &[
            &fullscreen_item,
            &break_item,
            &sound_item,
            &update_check_item,
            &autostart_item,
        ],
    )?;

    let menu = Menu::with_items(
        app,
        &[
            &stats_item,
            &separator()?,
            &skin_menu,
            &size_menu,
            &desk_menu,
            &accessory_menu,
            &separator()?,
            &move_item,
            &corner_item,
            &hide_item,
            &settings_menu,
            &separator()?,
            &update_item,
            &about_item,
            &quit_item,
        ],
    )?;

    *state.tray.lock().unwrap() = Some(TrayItems {
        stats: stats_item,
        update: update_item,
    });

    let mut tray = TrayIconBuilder::new()
        .tooltip("Miyavsu")
        .menu(&menu)
        .on_menu_event(move |app, event| {
            let id = event.id().as_ref();
            let state = app.state::<AppState>();

            // Tek seçimli gruplar: `grup:değer`
            if let Some((group, value)) = id.split_once(':') {
                if group == "opt" {
                    let Some(item) = toggles.iter().find(|item| item.id().as_ref() == id) else {
                        return;
                    };
                    let checked = item.is_checked().unwrap_or(false);
                    {
                        let mut settings = state.settings.lock().unwrap();
                        match value {
                            "seasonal" => settings.seasonal = checked,
                            "fullscreen" => settings.hide_fullscreen = checked,
                            "break" => settings.break_reminder = checked,
                            "sound" => settings.sound = checked,
                            "update" => settings.update_check = checked,
                            _ => return,
                        }
                        settings.save(app);
                    }
                    emit_settings(app);
                    refresh_visibility(app);
                    return;
                }

                // Yalnızca seçilen değer işaretli kalsın.
                let prefix = format!("{group}:");
                for item in radios.iter().filter(|item| item.id().as_ref().starts_with(&prefix)) {
                    let _ = item.set_checked(item.id().as_ref() == id);
                }
                {
                    let mut settings = state.settings.lock().unwrap();
                    match group {
                        "skin" => settings.skin = value.to_string(),
                        "desk" => settings.desk = value.to_string(),
                        "acc" => settings.accessory = value.to_string(),
                        "size" => {
                            let old_scale = settings.scale();
                            settings.size = value.to_string();
                            let moved = resize_window(&window, old_scale, settings.scale());
                            // Elle yerleştirilmiş kedinin kayıtlı konumu da kaysın.
                            if settings.position.is_some() {
                                settings.position = moved.or(settings.position);
                            }
                        }
                        _ => return,
                    }
                    settings.save(app);
                }
                emit_settings(app);
                return;
            }

            match id {
                "move" => {
                    // İşaretliyken pencere tıklamaları yakalar ve sürüklenebilir;
                    // işaret kaldırılınca yeni konum kaydedilir.
                    let moving = move_item.is_checked().unwrap_or(false);
                    state.moving.store(moving, Ordering::Relaxed);
                    refresh_visibility(app);
                    if !moving {
                        save_position(app, &window);
                    }
                }
                "corner" => {
                    let mut settings = state.settings.lock().unwrap();
                    settings.position = None;
                    settings.save(app);
                    place_bottom_right(&window, settings.scale());
                }
                "hide" => {
                    let hidden = hide_item.is_checked().unwrap_or(false);
                    state.user_hidden.store(hidden, Ordering::Relaxed);
                    refresh_visibility(app);
                }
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
                "update" => {
                    if let Err(err) = app.opener().open_url(RELEASES_URL, None::<&str>) {
                        eprintln!("İndirme sayfası açılamadı: {err}");
                    }
                }
                "about" => show_about(app),
                "quit" => {
                    if state.moving.load(Ordering::Relaxed) {
                        save_position(app, &window);
                    }
                    state.stats.lock().unwrap().save(app);
                    app.exit(0);
                }
                _ => {}
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
