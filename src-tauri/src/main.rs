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
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent, Wry,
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

/// Tepsi simgesinin kimliği.
const TRAY_ID: &str = "main";

/// Uygulamanın paylaşılan durumu.
pub struct AppState {
    pub settings: Mutex<Settings>,
    pub stats: Mutex<Stats>,
    /// Kullanıcı tepsi menüsünden "Kediyi gizle" dedi.
    pub user_hidden: AtomicBool,
    /// Başka bir uygulama tam ekranda çalışıyor.
    pub fullscreen: AtomicBool,
    /// "Kediyi taşı" açık: pencerenin tamamı tıklamaları yakalıyor.
    pub moving: AtomicBool,
    /// İmleç kedinin üstünde: kedi tıklanabilir (sağ tık menü, sol tık sürükleme).
    pub hover: AtomicBool,
    /// Kedi sürüklenip taşındı; yeni konum henüz diske yazılmadı.
    pub position_dirty: AtomicBool,
    /// Arayüze en son bildirilen görünürlük.
    pub visible: AtomicBool,
    /// GitHub'da bulunan daha yeni sürüm (varsa).
    pub newer_version: Mutex<Option<semver::Version>>,
    /// Menü satırları: olay işleyicisi ve diğer iş parçacıkları buradan erişir.
    /// Dil değişince menü baştan kurulur ve bu alan yenilenir.
    pub tray: Mutex<Option<TrayItems>>,
}

impl AppState {
    /// Geçerli arayüz dili.
    pub fn lang(&self) -> Lang {
        Lang::from_setting(&self.settings.lock().unwrap().language)
    }
}

/// Menü satırlarının bir kopyasını kilit dışına çıkarır.
///
/// Menü ve pencere çağrıları ana iş parçacığında çalışıp sonucu bekler; bu
/// yüzden böyle bir çağrı yapılırken hiçbir kilit tutulmamalıdır (yoksa ana
/// iş parçacığı aynı kilidi beklerken karşılıklı kilitlenme olur).
pub fn tray_items<T>(state: &AppState, pick: impl FnOnce(&TrayItems) -> T) -> Option<T> {
    state.tray.lock().unwrap().as_ref().map(pick)
}

pub struct TrayItems {
    /// Menünün kendisi: tepsi simgesinde ve kediye sağ tıklanınca gösterilir.
    menu: Menu<Wry>,
    pub stats: MenuItem<Wry>,
    pub update: MenuItem<Wry>,
    /// Tek seçimli grupların satırları (`grup:değer` kimlikli).
    radios: Vec<CheckMenuItem<Wry>>,
    /// Aç/kapa seçenekleri (`opt:ad` kimlikli).
    toggles: Vec<CheckMenuItem<Wry>>,
    move_item: CheckMenuItem<Wry>,
    hide_item: CheckMenuItem<Wry>,
    autostart_item: CheckMenuItem<Wry>,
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
    // Kilit bu satırın sonunda bırakılır; `lang()` aynı kilidi yeniden alır.
    let settings = state.settings.lock().unwrap().clone();
    UiSettings {
        settings,
        lang: state.lang().code(),
        visible: state.visible.load(Ordering::Relaxed),
    }
}

fn emit_settings(app: &AppHandle) {
    let state = app.state::<AppState>();
    let _ = app.emit("cat-settings", ui_settings(&state));
}

fn main() {
    tauri::Builder::default()
        // Tek kopya: uygulama açıkken simgeye tekrar tıklanırsa ikinci bir
        // kedi açılmaz; açık olan kedi görünür hale gelir ve gerinir.
        // (Bu eklenti ilk sırada kaydedilmelidir.)
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let state = app.state::<AppState>();
            state.user_hidden.store(false, Ordering::Relaxed);
            if let Some(hide_item) = tray_items(&state, |items| items.hide_item.clone()) {
                let _ = hide_item.set_checked(false);
            }
            refresh_visibility(app);
            let _ = app.emit("cat-poke", ());
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            report_latest_version,
            show_menu
        ])
        .setup(|app| {
            // macOS: Dock'ta simge gösterme, yalnızca menü çubuğunda dur.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle();
            let settings = Settings::load(handle);
            app.manage(AppState {
                stats: Mutex::new(Stats::load(handle)),
                settings: Mutex::new(settings.clone()),
                user_hidden: AtomicBool::new(false),
                fullscreen: AtomicBool::new(false),
                moving: AtomicBool::new(false),
                hover: AtomicBool::new(false),
                position_dirty: AtomicBool::new(false),
                visible: AtomicBool::new(true),
                newer_version: Mutex::new(None),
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
            remember_position_when_dragged(handle, &window);

            enable_autostart_on_first_run(handle);
            build_tray(handle)?;
            #[cfg(debug_assertions)]
            run_test_menu_events(handle);
            input::spawn(handle.clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("uygulama başlatılamadı");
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
    if let Some(update_item) = tray_items(&state, |items| items.update.clone()) {
        let _ = update_item.set_text(update_text(state.lang(), &latest));
        let _ = update_item.set_enabled(true);
    }
    *state.newer_version.lock().unwrap() = Some(latest);
}

fn update_text(lang: Lang, latest: &semver::Version) -> String {
    format!("{} v{latest}", lang.t("update.available"))
}

/// Kediye sağ tıklanınca arayüz bunu çağırır: tepsi menüsünün aynısı imlecin
/// olduğu yerde açılır.
#[tauri::command]
fn show_menu(app: AppHandle, window: WebviewWindow, state: State<AppState>) {
    let Some(menu) = tray_items(&state, |items| items.menu.clone()) else {
        return;
    };
    // Menü açıkken çağrı beklemesin diye iş ana iş parçacığının kuyruğuna
    // ayrı bir iş parçacığından bırakılır.
    thread::spawn(move || {
        let _ = app.run_on_main_thread(move || {
            if let Err(err) = window.popup_menu(&menu) {
                eprintln!("Menü açılamadı: {err}");
            }
        });
    });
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

/// Kedi fareyle sürüklenince yeni konumu hatırlar.
///
/// Yalnızca kullanıcının taşıması sayılır (imleç kedinin üstündeyken ya da
/// "Kediyi taşı" açıkken); açılıştaki ve menüden yapılan yerleştirmeler
/// sayılmaz. Konum burada yalnızca belleğe yazılır; diske `input` iş
/// parçacığı birkaç saniyede bir yazar (sürüklerken her adımda değil).
fn remember_position_when_dragged(app: &AppHandle, window: &WebviewWindow) {
    let app = app.clone();
    window.on_window_event(move |event| {
        let WindowEvent::Moved(position) = event else {
            return;
        };
        let state = app.state::<AppState>();
        let by_user =
            state.hover.load(Ordering::Relaxed) || state.moving.load(Ordering::Relaxed);
        if by_user {
            state.settings.lock().unwrap().position = Some((position.x, position.y));
            state.position_dirty.store(true, Ordering::Relaxed);
        }
    });
}

/// Kedinin görünüp görünmeyeceğini ve tıklamaları yakalayıp yakalamayacağını
/// hesaplar; görünürlük değiştiyse arayüze bildirir.
///
/// Gizlemek için pencere kapatılmaz; arayüz çizimi durdurur. Böylece kedi
/// geri gelirken çalışılan uygulamanın odağını çalmaz. Pencere yalnızca imleç
/// kedinin üstündeyken (ya da "Kediyi taşı" açıkken) tıklamaları yakalar;
/// bunun dışında ve gizliyken tıklamalar alttaki pencereye geçer.
pub fn refresh_visibility(app: &AppHandle) {
    let state = app.state::<AppState>();
    let hide_in_fullscreen = state.settings.lock().unwrap().hide_fullscreen;
    let visible = !state.user_hidden.load(Ordering::Relaxed)
        && !(hide_in_fullscreen && state.fullscreen.load(Ordering::Relaxed));

    if state.visible.swap(visible, Ordering::Relaxed) != visible {
        let _ = app.emit("cat-visible", visible);
    }
    if let Some(window) = app.get_webview_window("main") {
        let catch_clicks = visible
            && (state.moving.load(Ordering::Relaxed) || state.hover.load(Ordering::Relaxed));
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
        let title = app.state::<AppState>().lang().t("about.title");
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
    app: &AppHandle,
    lang: Lang,
    group: &'static str,
    values: &[&'static str],
    current: &str,
    all: &mut Vec<CheckMenuItem<Wry>>,
) -> tauri::Result<Vec<CheckMenuItem<Wry>>> {
    let mut items = Vec::new();
    for value in values {
        // Menü metinleri i18n tablosunda `grup:değer` anahtarıyla durur.
        let id = radio_id(group, value);
        let item = CheckMenuItem::with_id(app, id, lang.t(id), true, *value == current, None::<&str>)?;
        all.push(item.clone());
        items.push(item);
    }
    Ok(items)
}

/// `grup:değer` kimliğinin i18n tablosundaki sabit karşılığı.
fn radio_id(group: &str, value: &str) -> &'static str {
    const IDS: [&str; 22] = [
        "skin:scottish", "skin:tabby", "skin:british",
        "gender:male", "gender:female",
        "size:small", "size:medium", "size:large",
        "desk:wood", "desk:light", "desk:gamer", "desk:pastel",
        "acc:none", "acc:bowtie", "acc:glasses", "acc:headphones", "acc:braids", "acc:sidebraid", "acc:cap",
        "lang:auto", "lang:tr", "lang:en",
    ];
    IDS.into_iter()
        .find(|id| id.split_once(':') == Some((group, value)))
        .expect("her seçenek değerinin IDS içinde bir kimliği olmalı")
}

fn as_refs(items: &[CheckMenuItem<Wry>]) -> Vec<&dyn IsMenuItem<Wry>> {
    items.iter().map(|item| item as _).collect()
}

/// Menüyü geçerli dilde ve geçerli ayarlarla kurar.
fn build_menu(app: &AppHandle) -> tauri::Result<(Menu<Wry>, TrayItems)> {
    let state = app.state::<AppState>();
    let lang = state.lang();
    let t = |key: &'static str| lang.t(key);
    let settings = state.settings.lock().unwrap().clone();

    let check = |id: &'static str, checked: bool| {
        CheckMenuItem::with_id(app, id, t(id), true, checked, None::<&str>)
    };
    let separator = || PredefinedMenuItem::separator(app);
    let submenu = |title: &str, items: &[&dyn IsMenuItem<Wry>]| {
        Submenu::with_items(app, title, true, items)
    };

    // --- Tek seçimli gruplar ---
    let mut radios = Vec::new();
    let skins = radio_items(app, lang, "skin", &settings::SKINS, &settings.skin, &mut radios)?;
    let genders = radio_items(
        app,
        lang,
        "gender",
        &settings::GENDERS,
        &settings.gender,
        &mut radios,
    )?;
    let sizes = radio_items(app, lang, "size", &settings::SIZES, &settings.size, &mut radios)?;
    let desks = radio_items(app, lang, "desk", &settings::DESKS, &settings.desk, &mut radios)?;
    // Yalnızca seçili cinsiyete uygun aksesuarlar listelenir.
    let accessories = radio_items(
        app,
        lang,
        "acc",
        &settings::accessories_for(&settings.gender),
        &settings.accessory,
        &mut radios,
    )?;
    let languages = radio_items(
        app,
        lang,
        "lang",
        &settings::LANGUAGES,
        &settings.language,
        &mut radios,
    )?;

    // --- Aç/kapa seçenekleri ---
    let seasonal_item = check("opt:seasonal", settings.seasonal)?;
    let fullscreen_item = check("opt:fullscreen", settings.hide_fullscreen)?;
    let break_item = check("opt:break", settings.break_reminder)?;
    let sound_item = check("opt:sound", settings.sound)?;
    let update_check_item = check("opt:update", settings.update_check)?;
    let autostart_item = check("autostart", app.autolaunch().is_enabled().unwrap_or(false))?;
    let move_item = check("move", state.moving.load(Ordering::Relaxed))?;
    let hide_item = check("hide", state.user_hidden.load(Ordering::Relaxed))?;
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
    // Sürüm satırı: yeni sürüm bulunduysa indirme bağlantısına döner.
    let newer = state.newer_version.lock().unwrap().clone();
    let update_item = match &newer {
        Some(latest) => {
            MenuItem::with_id(app, "update", update_text(lang, latest), true, None::<&str>)?
        }
        None => {
            let text = format!("Miyavsu {}", app.package_info().version);
            MenuItem::with_id(app, "update", text, false, None::<&str>)?
        }
    };
    let corner_item = MenuItem::with_id(app, "corner", t("corner"), true, None::<&str>)?;
    let about_item = MenuItem::with_id(app, "about", t("about"), true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", t("quit"), true, None::<&str>)?;

    // --- Alt menüler ---
    // Kedi menüsü: üç kedi, altında erkek/kız seçimi.
    let mut skin_refs = as_refs(&skins);
    let skin_separator = separator()?;
    skin_refs.push(&skin_separator);
    skin_refs.extend(as_refs(&genders));
    let skin_menu = submenu(t("menu.cat"), &skin_refs)?;
    let size_menu = submenu(t("menu.size"), &as_refs(&sizes))?;
    let desk_menu = submenu(t("menu.desk"), &as_refs(&desks))?;
    let mut accessory_refs = as_refs(&accessories);
    let accessory_separator = separator()?;
    accessory_refs.push(&accessory_separator);
    accessory_refs.push(&seasonal_item);
    let accessory_menu = submenu(t("menu.accessory"), &accessory_refs)?;
    let language_menu = submenu(t("menu.language"), &as_refs(&languages))?;
    let settings_menu = submenu(
        t("menu.settings"),
        &[
            &fullscreen_item,
            &break_item,
            &sound_item,
            &update_check_item,
            &autostart_item,
            &separator()?,
            &language_menu,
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

    let items = TrayItems {
        menu: menu.clone(),
        stats: stats_item,
        update: update_item,
        radios,
        toggles,
        move_item,
        hide_item,
        autostart_item,
    };
    Ok((menu, items))
}

/// Menüyü baştan kurup tepsi simgesine takar (dil değişince çağrılır).
fn rebuild_menu(app: &AppHandle) {
    let state = app.state::<AppState>();
    match build_menu(app) {
        Ok((menu, items)) => {
            if let Some(tray) = app.tray_by_id(TRAY_ID) {
                let _ = tray.set_menu(Some(menu));
            }
            *state.tray.lock().unwrap() = Some(items);
        }
        Err(err) => eprintln!("Menü yeniden kurulamadı: {err}"),
    }
}

/// Sistem tepsisi simgesi: pencere tıklamaları geçirdiği için bütün ayarlar
/// ve çıkış buradadır.
fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let (menu, items) = build_menu(app)?;
    *state.tray.lock().unwrap() = Some(items);

    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Miyavsu")
        .menu(&menu)
        .on_menu_event(|app, event| on_menu_event(app, event.id().as_ref()));
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Geliştirme yardımcısı: `MIYAVSU_TEST_MENU="lang:en,size:large"` ortam
/// değişkeni verilirse, açılıştan birkaç saniye sonra bu menü satırlarına
/// tıklanmış gibi davranır. Menüye tıklanamayan ortamlarda (ör. ekransız
/// sınama) menü işleyicisini denemek içindir; yayın derlemesinde yoktur.
#[cfg(debug_assertions)]
fn run_test_menu_events(app: &AppHandle) {
    let Ok(ids) = std::env::var("MIYAVSU_TEST_MENU") else {
        return;
    };
    let app = app.clone();
    thread::spawn(move || {
        for id in ids.split(',').map(str::to_string) {
            thread::sleep(std::time::Duration::from_secs(3));
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || on_menu_event(&handle, &id));
        }
    });
}

/// Bir aç/kapa satırının şu anki işaret durumu.
fn is_checked(item: &CheckMenuItem<Wry>) -> bool {
    item.is_checked().unwrap_or(false)
}

fn on_menu_event(app: &AppHandle, id: &str) {
    let state = app.state::<AppState>();
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    // `grup:değer` kimlikli satırlar: aç/kapa seçenekleri ve tek seçimli gruplar.
    if let Some((group, value)) = id.split_once(':') {
        if group == "opt" {
            let toggle = tray_items(&state, |items| {
                items.toggles.iter().find(|item| item.id().as_ref() == id).cloned()
            });
            let Some(Some(toggle)) = toggle else {
                return;
            };
            let checked = is_checked(&toggle);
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
        let radios = tray_items(&state, |items| items.radios.clone()).unwrap_or_default();
        for item in radios.iter().filter(|item| item.id().as_ref().starts_with(&prefix)) {
            let _ = item.set_checked(item.id().as_ref() == id);
        }
        let mut resize = None;
        {
            let mut settings = state.settings.lock().unwrap();
            match group {
                "skin" => settings.skin = value.to_string(),
                "gender" => {
                    settings.gender = value.to_string();
                    // Takılı aksesuar yeni cinsiyete uygun değilse çıkarılır.
                    if !settings::accessory_allowed(&settings.gender, &settings.accessory) {
                        settings.accessory = "none".to_string();
                    }
                }
                "desk" => settings.desk = value.to_string(),
                "acc" => settings.accessory = value.to_string(),
                "lang" => settings.language = value.to_string(),
                "size" => {
                    resize = Some((settings.scale(), Settings::scale_of(value)));
                    settings.size = value.to_string();
                }
                _ => return,
            }
            settings.save(app);
        }
        if let Some((old_scale, new_scale)) = resize {
            // Pencere çağrıları kilit tutulmadan yapılır.
            let moved = resize_window(&window, old_scale, new_scale);
            let mut settings = state.settings.lock().unwrap();
            // Elle yerleştirilmiş kedinin kayıtlı konumu da kaysın.
            if settings.position.is_some() && moved.is_some() {
                settings.position = moved;
                settings.save(app);
            }
        }
        if group == "lang" || group == "gender" {
            // Dil değişince metinler, cinsiyet değişince aksesuar listesi
            // değiştiği için menü baştan kurulur.
            rebuild_menu(app);
        }
        emit_settings(app);
        return;
    }

    // Bu satırların işaret durumu menüden okunur.
    let Some((move_item, hide_item, autostart_item)) = tray_items(&state, |items| {
        (
            items.move_item.clone(),
            items.hide_item.clone(),
            items.autostart_item.clone(),
        )
    }) else {
        return;
    };
    let (moving, hidden, autostart) = (
        is_checked(&move_item),
        is_checked(&hide_item),
        is_checked(&autostart_item),
    );

    match id {
        "move" => {
            // İşaretliyken pencere tıklamaları yakalar ve sürüklenebilir;
            // işaret kaldırılınca yeni konum kaydedilir.
            state.moving.store(moving, Ordering::Relaxed);
            refresh_visibility(app);
            if !moving {
                save_position(app, &window);
            }
        }
        "corner" => {
            let scale = {
                let mut settings = state.settings.lock().unwrap();
                settings.position = None;
                settings.save(app);
                settings.scale()
            };
            place_bottom_right(&window, scale);
        }
        "hide" => {
            state.user_hidden.store(hidden, Ordering::Relaxed);
            refresh_visibility(app);
        }
        "autostart" => {
            let manager = app.autolaunch();
            let result = if autostart {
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
}
