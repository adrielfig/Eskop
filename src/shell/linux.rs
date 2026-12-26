//! What comes from Linux: the window, the tray icon, passwords, DNS and starting with the computer.

mod crypto;
mod dates;
mod webview;

use crate::theme::Theme;
use crate::{APP, Start, owl, with_app};
use base64::prelude::*;
pub use crypto::{random, sha256};
use crypto::{seal, unseal};
pub use dates::Date;
use gtk::gio::{self, ResolverRecordType};
use gtk::glib::{self, ControlFlow, Propagation};
use gtk::prelude::*;
use gtk::{FileChooserAction, FileChooserNative, ResponseType};
use ksni::blocking::TrayMethods;
use secret_service::EncryptionType;
use secret_service::blocking::SecretService;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::error::Error;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;
use webkit2gtk::{HardwareAccelerationPolicy, SettingsExt, WebViewExt};
pub use webview::{Page, make_page};
use wry::{WebView, WebViewBuilder, WebViewBuilderExtUnix, WebViewExtUnix};

const APP_ID: &str = "io.github.adrielfig.Eskop";

/// After this long hidden, the page is put away to save memory.
const PUT_AWAY_AFTER: Duration = Duration::from_secs(30);

/// Shows the window and handles its events until the person exits.
pub fn run(start: Start) -> Result<(), Box<dyn Error>> {
    let app = gtk::Application::new(Some(APP_ID), Default::default());
    let start = Cell::new(Some(start));
    let failed = Rc::new(RefCell::new(None));
    let failure = failed.clone();
    // Opening the program again calls the one that is already open.
    app.connect_activate(move |app| match start.take() {
        Some(start) => {
            follow_dark_mode();
            let window = Window::new(app);
            if let Err(e) = crate::open(start, window, Tray::new(app)) {
                *failure.borrow_mut() = Some(e);
                app.quit();
            }
        }
        None => crate::show_window(),
    });
    app.run_with_args::<&str>(&[]);
    APP.with(|app| app.take());
    failed.take().map_or(Ok(()), Err)
}

pub fn show_error(text: &str) {
    if gtk::init().is_ok() {
        let dialog = gtk::MessageDialog::builder().text(text).buttons(gtk::ButtonsType::Close);
        dialog.message_type(gtk::MessageType::Error).build().run();
    } else {
        eprintln!("{text}");
    }
}

#[derive(Clone)]
pub struct Window(gtk::ApplicationWindow);

impl Window {
    fn new(app: &gtk::Application) -> Self {
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Eskop")
            .icon_name(APP_ID)
            .default_width(1200)
            .default_height(760)
            .build();
        // The page has a title bar of its own. A hidden one still gives the window its edges.
        let title_bar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        title_bar.set_no_show_all(true);
        window.set_titlebar(Some(&title_bar));
        window.connect_delete_event(|window, _| {
            window.hide();
            glib::timeout_add_local(PUT_AWAY_AFTER, {
                let window = window.clone();
                move || match window.is_visible() || crate::put_page_away() {
                    true => ControlFlow::Break,
                    false => ControlFlow::Continue,
                }
            });
            Propagation::Stop
        });
        window.connect_is_maximized_notify(|window| {
            let is_maximized = window.is_maximized();
            with_app(|app| app.script(&format!("showMaximized({is_maximized})")));
        });
        Window(window)
    }

    pub fn show(&self) {
        self.0.show_all();
        self.0.present();
    }

    pub fn add_page(&self, page: WebViewBuilder, uses_gpu: bool) -> wry::Result<WebView> {
        if let Some(old) = self.0.child() {
            self.0.remove(&old);
        }
        let place = gtk::Box::new(gtk::Orientation::Vertical, 0);
        place.set_size_request(760, 480);
        self.0.add(&place);
        let page = page.build_gtk(&place)?;
        if let Some(settings) = WebViewExt::settings(&page.webview())
            && !uses_gpu
        {
            settings.set_hardware_acceleration_policy(HardwareAccelerationPolicy::Never);
        }
        self.0.show_all();
        Ok(page)
    }

    /// What the other threads use to call the window.
    pub fn waker(&self) -> impl Fn() + Send + Sync + use<> {
        || {
            let priority = glib::Priority::DEFAULT;
            glib::idle_add_full(priority, || {
                crate::catch_up();
                ControlFlow::Break
            });
        }
    }

    pub fn minimize(&self) {
        self.0.iconify();
    }

    pub fn maximize(&self) {
        self.0.maximize();
    }

    pub fn restore(&self) {
        self.0.unmaximize();
    }

    pub fn close(&self) {
        self.0.close();
    }

    /// Goes on with the click that the page received, as if it was on a title bar.
    pub fn drag(&self) {
        if let Some((x, y)) = self.pointer() {
            self.0.begin_move_drag(1, x, y, gtk::current_event_time());
        }
    }

    pub fn resize_from_top(&self) {
        if let Some((x, y)) = self.pointer() {
            let edge = gtk::gdk::WindowEdge::North;
            self.0.begin_resize_drag(edge, 1, x, y, gtk::current_event_time());
        }
    }

    fn pointer(&self) -> Option<(i32, i32)> {
        let (_, x, y) = self.0.display().default_seat()?.pointer()?.position();
        Some((x, y))
    }

    pub fn is_maximized(&self) -> bool {
        self.0.is_maximized()
    }

    pub fn is_in_front(&self) -> bool {
        self.0.is_active()
    }

    /// The page draws the whole window here.
    pub fn follow_theme(&self, _: &Theme) {}

    pub fn quit(&self) {
        if let Some(app) = self.0.application() {
            app.quit();
        }
    }

    pub fn confirm(&self, question: &str) -> bool {
        let dialog = gtk::MessageDialog::builder()
            .transient_for(&self.0)
            .modal(true)
            .message_type(gtk::MessageType::Warning)
            .buttons(gtk::ButtonsType::OkCancel)
            .text(question)
            .build();
        dialog.set_default_response(ResponseType::Cancel);
        let answer = dialog.run();
        dialog.close();
        answer == ResponseType::Ok
    }

    fn dialog(&self, action: FileChooserAction) -> FileChooserNative {
        FileChooserNative::new(None, Some(&self.0), action, None, None)
    }

    pub fn pick_files(&self) -> Vec<PathBuf> {
        let dialog = self.dialog(FileChooserAction::Open);
        dialog.set_select_multiple(true);
        if dialog.run() == ResponseType::Accept { dialog.filenames() } else { Vec::new() }
    }

    pub fn pick_image(&self) -> Option<PathBuf> {
        let dialog = self.dialog(FileChooserAction::Open);
        let images = gtk::FileFilter::new();
        for kind in ["jpg", "jpeg", "png", "webp", "gif", "bmp"] {
            images.add_pattern(&format!("*.{kind}"));
        }
        dialog.add_filter(images);
        if dialog.run() == ResponseType::Accept { dialog.filename() } else { None }
    }

    pub fn pick_place_to_save(&self, name: &str) -> Option<PathBuf> {
        let dialog = self.dialog(FileChooserAction::Save);
        dialog.set_do_overwrite_confirmation(true);
        dialog.set_current_name(name);
        if dialog.run() == ResponseType::Accept { dialog.filename() } else { None }
    }
}

/// The icon, for the desktops that have a place for it.
pub struct Tray {
    icon: Option<ksni::blocking::Handle<Icon>>,
    app: gtk::Application,
}

struct Icon {
    unread: bool,
    tip: String,
    choices: [&'static str; 3],
}

impl Tray {
    fn new(app: &gtk::Application) -> Self {
        let icon = Icon { unread: false, tip: "Eskop".into(), choices: [""; 3] };
        // The desktop may still be starting too.
        let icon = icon.assume_sni_available(true).spawn().ok();
        Tray { icon, app: app.clone() }
    }

    /// The menu tells the place of the choice to `on_tray_choice`.
    pub fn show(&mut self, unread: bool, tip: &str, choices: [&'static str; 3]) {
        if let Some(icon) = &self.icon {
            let tip = tip.to_string();
            icon.update(|icon| *icon = Icon { unread, tip, choices });
        }
    }

    /// `account` is the address that received it, or empty.
    pub fn balloon(&self, title: &str, text: &str, account: &str) {
        let notification = gio::Notification::new(title);
        notification.set_body(Some(format!("{text}\n{account}").trim_end()));
        self.app.send_notification(None, &notification);
    }
}

impl ksni::Tray for Icon {
    fn id(&self) -> String {
        APP_ID.into()
    }

    fn title(&self) -> String {
        self.tip.clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip { title: self.tip.clone(), ..Default::default() }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let icon = |size| {
            let opacity_first = |[r, g, b, a]: [u8; 4]| [a, r, g, b];
            let data = owl::pixels(size, self.unread).flat_map(opacity_first).collect();
            ksni::Icon { width: size, height: size, data }
        };
        vec![icon(22), icon(48)]
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        let line = |(at, text): (usize, &&str)| {
            let activate = Box::new(move |_: &mut Self, _| choose(at));
            ksni::menu::StandardItem { label: text.to_string(), activate, ..Default::default() }
        };
        self.choices.iter().enumerate().map(|choice| line(choice).into()).collect()
    }

    fn activate(&mut self, _x: i32, _y: i32, _token: Option<String>) {
        choose(0);
    }
}

/// The menu answers in another thread, but the window is in this one.
fn choose(choice: usize) {
    glib::idle_add_once(move || crate::on_tray_choice(choice));
}

static IS_DARK: AtomicBool = AtomicBool::new(false);

pub fn is_dark() -> bool {
    IS_DARK.load(Relaxed)
}

/// Asks the desktop, now and each time that it changes. The page follows the same setting.
fn follow_dark_mode() {
    const PORTAL: &str = "org.freedesktop.portal.Desktop";
    const PATH: &str = "/org/freedesktop/portal/desktop";
    const SETTINGS: &str = "org.freedesktop.portal.Settings";
    const PLACE: (&str, &str) = ("org.freedesktop.appearance", "color-scheme");

    let use_dark = |value: &glib::Variant| {
        let mut value = value.clone();
        while value.type_() == glib::VariantTy::VARIANT {
            value = value.child_value(0);
        }
        let is_dark = value.get::<u32>() == Some(1);
        IS_DARK.store(is_dark, Relaxed);
        if let Some(settings) = gtk::Settings::default() {
            settings.set_gtk_application_prefer_dark_theme(is_dark);
        }
        with_app(|app| app.restyle());
    };
    let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else {
        return;
    };
    let question = Some(&PLACE.to_variant());
    let flags = gio::DBusCallFlags::NONE;
    let answer = bus.call_sync(
        Some(PORTAL),
        PATH,
        SETTINGS,
        "Read",
        question,
        None,
        flags,
        1000,
        gio::Cancellable::NONE,
    );
    if let Ok(answer) = answer {
        use_dark(&answer.child_value(0));
    }
    let changed = bus.subscribe_to_signal(
        Some(PORTAL),
        Some(SETTINGS),
        Some("SettingChanged"),
        Some(PATH),
        Some(PLACE.0),
        gio::DBusSignalFlags::NONE,
        move |signal| {
            if signal.parameters.child_value(1).str() == Some(PLACE.1) {
                use_dark(&signal.parameters.child_value(2));
            }
        },
    );
    std::mem::forget(changed); // until the program ends
}

/// The names of the fonts of this PC.
pub fn fonts() -> Vec<String> {
    let Some(context) = gtk::gdk::pango_context_get() else {
        return Vec::new();
    };
    let mut fonts: Vec<String> =
        context.list_families().iter().map(|family| family.name().into()).collect();
    fonts.sort();
    fonts
}

/// Opens a page in the browser.
pub fn open(address: &str) {
    if let Ok(mut opener) = Command::new("xdg-open").arg(address).spawn() {
        std::thread::spawn(move || opener.wait());
    }
}

/// Saved files cannot be run until the person allows it.
pub fn mark_as_downloaded(_: &Path) {}

/// The language of the system, such as "pt-BR".
pub fn language() -> String {
    let names = glib::language_names();
    let name = names.first().map_or("", |name| name.as_str());
    name.split(['.', '@']).next().unwrap_or_default().replace('_', "-")
}

/// Separates the accents from the letters.
pub fn decompose(text: &str) -> String {
    glib::normalize(text, glib::NormalizeMode::Default).into()
}

/// The program is in a folder of the system, so the messages stay with those of the person.
pub fn data_folder(_exe: &Path) -> PathBuf {
    let folder = glib::user_data_dir().join("eskop");
    let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder);
    folder
}

/// The type of the files with this extension.
pub fn content_type(extension: &str) -> String {
    let (kind, _) = gio::content_type_guess(Some(format!("file.{extension}")), None::<&[u8]>);
    let kind = gio::content_type_get_mime_type(&kind);
    kind.map_or("application/octet-stream".into(), Into::into)
}

/// What protects the passwords. It is kept by the keyring of the desktop.
fn key() -> Result<[u8; 32], String> {
    static KEY: Mutex<Option<[u8; 32]>> = Mutex::new(None);
    let mut known = KEY.lock().unwrap();
    if let Some(key) = *known {
        return Ok(key);
    }
    // Some desktops have no keyring. There, only the permissions of a file protect the key.
    let file = data_folder(Path::new("")).join("eskop.key");
    let key = match std::fs::read(&file) {
        Ok(key) => key,
        Err(_) => match SecretService::connect(EncryptionType::Dh) {
            Ok(keyring) => key_in(&keyring).map_err(|e| e.to_string())?,
            Err(e) if format!("{e:?}").contains("ServiceUnknown") => {
                new_key_file(&file).map_err(|e| e.to_string())?
            }
            Err(e) => return Err(e.to_string()),
        },
    };
    let key = key.try_into().map_err(|_| "the key of the passwords is damaged")?;
    *known = Some(key);
    Ok(key)
}

fn key_in(keyring: &SecretService) -> Result<Vec<u8>, secret_service::Error> {
    let place = HashMap::from([("application", APP_ID)]);
    let found = keyring.search_items(place.clone())?;
    if let Some(item) = found.unlocked.first().or(found.locked.first()) {
        item.unlock()?;
        // As text, because some keyrings show it.
        return Ok(BASE64_STANDARD.decode(item.get_secret()?).unwrap_or_default());
    }
    let key = random::<32>();
    let collection = keyring.get_default_collection()?;
    collection.unlock()?;
    let text = BASE64_STANDARD.encode(key);
    collection.create_item("Eskop", place, text.as_bytes(), false, "text/plain")?;
    Ok(key.into())
}

fn new_key_file(path: &Path) -> std::io::Result<Vec<u8>> {
    let key = random::<32>();
    let mut file =
        std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?;
    std::io::Write::write_all(&mut file, &key)?;
    Ok(key.into())
}

/// Only this person, on this PC, can decrypt it.
pub fn encrypt(text: &str) -> Result<Vec<u8>, String> {
    seal(&key()?, text)
}

pub fn decrypt(secret: &[u8]) -> Result<String, String> {
    unseal(&key()?, secret)
}

/// The server that receives the mail of a domain.
pub fn mail_server(domain: &str) -> Option<String> {
    let resolver = gio::Resolver::default();
    let records =
        resolver.lookup_records(domain, ResolverRecordType::Mx, gio::Cancellable::NONE).ok()?;
    let servers = records.iter().filter_map(|record| record.get::<(u16, String)>());
    let (_, name) = servers.min_by_key(|(preference, _)| *preference)?;
    Some(name.trim_end_matches('.').into())
}

fn startup_file() -> PathBuf {
    glib::user_config_dir().join("autostart").join(format!("{APP_ID}.desktop"))
}

pub fn starts_with_computer() -> bool {
    startup_file().exists()
}

/// Registers this program where it is now, or removes it from the startup list.
pub fn set_start_with_computer(on: bool, exe: &Path) -> bool {
    let file = startup_file();
    if !on {
        return std::fs::remove_file(file).is_ok();
    }
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=Eskop\nIcon={APP_ID}\nExec=\"{}\" --hidden\n",
        exe.display()
    );
    let _ = file.parent().map(std::fs::create_dir_all);
    std::fs::write(file, entry).is_ok()
}
