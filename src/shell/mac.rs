//! What comes from the Mac: the window, the icon in the menu bar, passwords, DNS and starting with
//! the computer.

mod crypto;
mod dates;
mod dns;
mod webview;

use crate::theme::Theme;
use crate::{APP, Start, owl, with_app};
use block2::RcBlock;
pub use crypto::{random, sha256};
use crypto::{seal, unseal};
pub use dates::Date;
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{
    AllocAnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class,
    msg_send, sel,
};
use objc2_app_kit::*;
use objc2_foundation::*;
use objc2_uniform_type_identifiers::{UTType, UTTypeImage};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest,
    UNUserNotificationCenter,
};
use security_framework::passwords::{get_generic_password, set_generic_password};
use std::cell::{Cell, RefCell};
use std::error::Error;
use std::ffi::{CString, c_char, c_int};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{NonNull, null_mut};
use std::sync::Mutex;
use std::time::Duration;
pub use webview::{Page, make_page};
use wry::raw_window_handle::{AppKitWindowHandle, RawWindowHandle, WindowHandle};
use wry::{WebView, WebViewBuilder};

const APP_ID: &str = "io.github.adrielfig.Eskop";

/// After this long hidden, the page is put away to save memory.
const PUT_AWAY_AFTER: Duration = Duration::from_secs(30);

/// Shows the window and handles its events until the person exits.
pub fn run(start: Start) -> Result<(), Box<dyn Error>> {
    let mtm = MainThreadMarker::new().ok_or("this is not the main thread")?;
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let delegate = Delegate::new(mtm, start);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run(); // does not come back: the Mac ends the program
    Ok(())
}

pub fn show_error(text: &str) {
    if let Some(mtm) = MainThreadMarker::new() {
        let alert = NSAlert::new(mtm);
        alert.setMessageText(&NSString::from_str(text));
        alert.runModal();
    }
}

/// Receives what happens to the program and to its window.
struct Ivars {
    start: Cell<Option<Start>>,
    window: RefCell<Option<Window>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn launched(&self, _: &NSNotification) {
            let Some(start) = self.ivars().start.take() else {
                return;
            };
            let app = NSApplication::sharedApplication(self.mtm());
            add_shortcuts(&app, self);
            let window = Window::new(self);
            *self.ivars().window.borrow_mut() = Some(window.clone());
            if let Err(e) = crate::open(start, window, Tray::new(self)) {
                show_error(&e.to_string());
                app.terminate(None);
            }
        }

        /// Opening the program again calls the one that is already open.
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn reopened(&self, _: &NSApplication, _: bool) -> bool {
            crate::show_window();
            false
        }

        #[unsafe(method(applicationWillTerminate:))]
        fn terminated(&self, _: &NSNotification) {
            APP.with(|app| app.take());
        }
    }

    unsafe impl NSWindowDelegate for Delegate {
        #[unsafe(method(windowShouldClose:))]
        fn closing(&self, window: &NSWindow) -> bool {
            window.orderOut(None);
            put_page_away_later(self);
            false
        }

        #[unsafe(method(windowDidResize:))]
        fn resized(&self, _: &NSNotification) {
            let is_maximized = self.is_maximized();
            with_app(|app| app.script(&format!("showMaximized({is_maximized})")));
        }
    }

    impl Delegate {
        #[unsafe(method(choose:))]
        fn choose(&self, item: &NSMenuItem) {
            crate::on_tray_choice(item.tag() as usize);
        }

        #[unsafe(method(themeChanged:))]
        fn theme_changed(&self, _: &NSNotification) {
            with_app(|app| app.restyle());
        }

        #[unsafe(method(putPageAway))]
        fn put_page_away(&self) {
            let is_visible = self.ivars().window.borrow().as_ref().is_some_and(|w| w.0.isVisible());
            if !is_visible && !crate::put_page_away() {
                put_page_away_later(self);
            }
        }
    }
);

impl Delegate {
    fn new(mtm: MainThreadMarker, start: Start) -> Retained<Self> {
        let ivars = Ivars { start: Cell::new(Some(start)), window: RefCell::new(None) };
        let this = Self::alloc(mtm).set_ivars(ivars);
        let this: Retained<Self> = unsafe { msg_send![super(this), init] };
        let changed = NSString::from_str("AppleInterfaceThemeChangedNotification");
        let center = NSDistributedNotificationCenter::defaultCenter();
        unsafe {
            let observer: &AnyObject = &this;
            center.addObserver_selector_name_object(
                observer,
                sel!(themeChanged:),
                Some(&changed),
                None,
            );
        }
        this
    }

    fn is_maximized(&self) -> bool {
        self.ivars().window.borrow().as_ref().is_some_and(Window::is_maximized)
    }
}

fn put_page_away_later(delegate: &Delegate) {
    unsafe {
        let (what, when) = (sel!(putPageAway), PUT_AWAY_AFTER.as_secs_f64());
        delegate.performSelector_withObject_afterDelay(what, None, when);
    }
}

/// The Mac only knows the shortcuts that are in the menu of the program. These have no text, so
/// they are not shown there.
fn add_shortcuts(app: &NSApplication, delegate: &Delegate) {
    let mtm = delegate.mtm();
    let menu = NSMenu::new(mtm);
    let shortcuts = [
        (sel!(cut:), "x"),
        (sel!(copy:), "c"),
        (sel!(paste:), "v"),
        (sel!(selectAll:), "a"),
        (sel!(undo:), "z"),
        (sel!(redo:), "Z"),
        (sel!(performMiniaturize:), "m"),
        (sel!(performClose:), "w"),
        (sel!(hide:), "h"),
    ];
    for (action, key) in shortcuts {
        menu.addItem(&menu_item(mtm, "", action, key));
    }
    let quit = menu_item(mtm, "", sel!(choose:), "q");
    quit.setTag(2);
    unsafe { quit.setTarget(Some(delegate)) };
    menu.addItem(&quit);
    for item in menu.itemArray() {
        item.setHidden(true);
        item.setAllowsKeyEquivalentWhenHidden(true);
    }
    let place = NSMenuItem::new(mtm);
    place.setSubmenu(Some(&menu));
    let bar = NSMenu::new(mtm);
    bar.addItem(&place);
    app.setMainMenu(Some(&bar));
}

fn menu_item(mtm: MainThreadMarker, text: &str, action: Sel, key: &str) -> Retained<NSMenuItem> {
    let (text, key) = (NSString::from_str(text), NSString::from_str(key));
    let item = NSMenuItem::alloc(mtm);
    unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(item, &text, Some(action), &key) }
}

#[derive(Clone)]
pub struct Window(Retained<NSWindow>);

impl Window {
    fn new(delegate: &Delegate) -> Self {
        let mtm = delegate.mtm();
        let style = NSWindowStyleMask::Titled
            | NSWindowStyleMask::Closable
            | NSWindowStyleMask::Miniaturizable
            | NSWindowStyleMask::Resizable
            | NSWindowStyleMask::FullSizeContentView;
        let place = NSRect::new(NSPoint::ZERO, NSSize::new(1200.0, 760.0));
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                place,
                style,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str("Eskop"));
        window.setContentMinSize(NSSize::new(760.0, 480.0));
        // The page has a title bar of its own, with its own buttons.
        window.setTitlebarAppearsTransparent(true);
        window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
        let buttons = [
            NSWindowButton::CloseButton,
            NSWindowButton::MiniaturizeButton,
            NSWindowButton::ZoomButton,
        ];
        for button in buttons {
            if let Some(button) = window.standardWindowButton(button) {
                button.setHidden(true);
            }
        }
        window.setDelegate(Some(ProtocolObject::from_ref(delegate)));
        window.center();
        Window(window)
    }

    pub fn show(&self) {
        self.0.makeKeyAndOrderFront(None);
        #[allow(deprecated)] // the new way needs macOS 14
        NSApplication::sharedApplication(self.0.mtm()).activateIgnoringOtherApps(true);
    }

    /// The Mac always uses the video card.
    pub fn add_page(&self, page: WebViewBuilder, _uses_gpu: bool) -> wry::Result<WebView> {
        let view = self.0.contentView().ok_or(wry::Error::UnsupportedWindowHandle)?;
        let handle = AppKitWindowHandle::new(NonNull::from(&*view).cast());
        // SAFETY: the window owns the view, and lives longer than this call.
        let handle = unsafe { WindowHandle::borrow_raw(RawWindowHandle::AppKit(handle)) };
        page.build(&handle)
    }

    /// What the other threads use to call the window.
    pub fn waker(&self) -> impl Fn() + Send + Sync + use<> {
        || DispatchQueue::main().exec_async(crate::catch_up)
    }

    pub fn minimize(&self) {
        self.0.miniaturize(None);
    }

    pub fn maximize(&self) {
        self.0.zoom(None);
    }

    pub fn restore(&self) {
        self.0.zoom(None);
    }

    pub fn close(&self) {
        self.0.performClose(None);
    }

    /// Goes on with the click that the page received, as if it was on a title bar.
    pub fn drag(&self) {
        let click = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            NSEventType::LeftMouseDown,
            self.0.mouseLocationOutsideOfEventStream(),
            NSEventModifierFlags::empty(),
            0.0,
            self.0.windowNumber(),
            None,
            0,
            1,
            1.0,
        );
        if let Some(click) = click {
            self.0.performWindowDragWithEvent(&click);
        }
    }

    /// The Mac does it by itself.
    pub fn resize_from_top(&self) {}

    pub fn is_maximized(&self) -> bool {
        self.0.isZoomed()
    }

    pub fn is_in_front(&self) -> bool {
        self.0.isKeyWindow()
    }

    /// For the edges, which the Mac draws.
    pub fn follow_theme(&self, theme: &Theme) {
        let name =
            unsafe { if theme.is_dark { NSAppearanceNameDarkAqua } else { NSAppearanceNameAqua } };
        self.0.setAppearance(NSAppearance::appearanceNamed(name).as_deref());
    }

    pub fn quit(&self) {
        NSApplication::sharedApplication(self.0.mtm()).terminate(None);
    }

    pub fn confirm(&self, question: &str) -> bool {
        let alert = NSAlert::new(self.0.mtm());
        alert.setAlertStyle(NSAlertStyle::Warning);
        alert.setMessageText(&NSString::from_str(question));
        for name in ["OK", "Cancel"] {
            alert.addButtonWithTitle(&word_of_the_system(name));
        }
        alert.runModal() == NSAlertFirstButtonReturn
    }

    pub fn pick_files(&self) -> Vec<PathBuf> {
        let panel = NSOpenPanel::openPanel(self.0.mtm());
        panel.setAllowsMultipleSelection(true);
        if panel.runModal() != NSModalResponseOK {
            return Vec::new();
        }
        panel.URLs().iter().filter_map(|url| url.to_file_path()).collect()
    }

    pub fn pick_image(&self) -> Option<PathBuf> {
        let panel = NSOpenPanel::openPanel(self.0.mtm());
        panel.setAllowedContentTypes(&NSArray::from_slice(&[unsafe { UTTypeImage }]));
        (panel.runModal() == NSModalResponseOK).then(|| panel.URL()?.to_file_path())?
    }

    pub fn pick_place_to_save(&self, name: &str) -> Option<PathBuf> {
        let panel = NSSavePanel::savePanel(self.0.mtm());
        panel.setNameFieldStringValue(&NSString::from_str(name));
        (panel.runModal() == NSModalResponseOK).then(|| panel.URL()?.to_file_path())?
    }
}

/// The buttons of the dialogs, in the language of the Mac.
fn word_of_the_system(word: &str) -> Retained<NSString> {
    let word = NSString::from_str(word);
    let system = NSBundle::bundleWithIdentifier(&NSString::from_str("com.apple.AppKit"));
    system.map_or(word.clone(), |b| b.localizedStringForKey_value_table(&word, Some(&word), None))
}

/// The icon in the menu bar.
pub struct Tray {
    icon: Retained<NSStatusItem>,
    delegate: Retained<Delegate>,
}

impl Tray {
    fn new(delegate: &Delegate) -> Self {
        let icon = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
        Tray { icon, delegate: delegate.retain() }
    }

    /// The menu tells the place of the choice to `on_tray_choice`.
    pub fn show(&mut self, unread: bool, tip: &str, choices: [&'static str; 3]) {
        let mtm = self.delegate.mtm();
        if let Some(button) = self.icon.button(mtm) {
            button.setImage(owl_image(unread).as_deref());
            button.setToolTip(Some(&NSString::from_str(tip)));
        }
        let menu = NSMenu::new(mtm);
        for (at, text) in choices.into_iter().enumerate() {
            let item = menu_item(mtm, text, sel!(choose:), "");
            item.setTag(at as isize);
            unsafe { item.setTarget(Some(&self.delegate)) };
            menu.addItem(&item);
        }
        self.icon.setMenu(Some(&menu));
    }

    /// `account` is the address that received it, or empty.
    pub fn balloon(&self, title: &str, text: &str, account: &str) {
        // The Mac ends the programs that ask this without being in an .app folder.
        if NSBundle::mainBundle().bundleIdentifier().is_none() {
            return;
        }
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(title));
        content.setSubtitle(&NSString::from_str(account));
        content.setBody(&NSString::from_str(text));
        let id = NSUUID::new().UUIDString();
        let request =
            UNNotificationRequest::requestWithIdentifier_content_trigger(&id, &content, None);
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let send = RcBlock::new(move |allowed: objc2::runtime::Bool, _: *mut NSError| {
            if allowed.as_bool() {
                let center = UNUserNotificationCenter::currentNotificationCenter();
                center.addNotificationRequest_withCompletionHandler(&request, None);
            }
        });
        let kinds = UNAuthorizationOptions::Alert;
        center.requestAuthorizationWithOptions_completionHandler(kinds, &send);
    }
}

fn owl_image(unread: bool) -> Option<Retained<NSImage>> {
    const SIZE: isize = 36; // twice the size in the bar, for the sharp screens
    let pixels: Vec<u8> = owl::pixels(SIZE as i32, unread).flatten().collect();
    unsafe {
        let picture = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            null_mut(),
            SIZE,
            SIZE,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            SIZE * 4,
            32,
        )?;
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), picture.bitmapData(), pixels.len());
        let image = NSImage::initWithSize(NSImage::alloc(), NSSize::new(18.0, 18.0));
        image.addRepresentation(&picture);
        Some(image)
    }
}

pub fn is_dark() -> bool {
    let style = NSString::from_str("AppleInterfaceStyle");
    NSUserDefaults::standardUserDefaults().stringForKey(&style).is_some() // absent in light mode
}

/// The names of the fonts of this Mac.
pub fn fonts() -> Vec<String> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Vec::new();
    };
    let fonts = NSFontManager::sharedFontManager(mtm).availableFontFamilies();
    fonts.iter().map(|font| font.to_string()).collect()
}

/// Opens a page in the browser.
pub fn open(address: &str) {
    if let Ok(mut opener) = Command::new("/usr/bin/open").arg(address).spawn() {
        std::thread::spawn(move || opener.wait());
    }
}

/// `Info.plist` asks the Mac to do it.
pub fn mark_as_downloaded(_: &Path) {}

/// The language of the system, such as "pt-BR".
pub fn language() -> String {
    NSLocale::preferredLanguages().firstObject().map(|name| name.to_string()).unwrap_or_default()
}

/// Separates the accents from the letters.
pub fn decompose(text: &str) -> String {
    NSString::from_str(text).decomposedStringWithCanonicalMapping().to_string()
}

/// A program of the Mac is a folder that is replaced whole, so the messages stay out of it.
pub fn data_folder(_exe: &Path) -> PathBuf {
    let home = std::env::home_dir().unwrap_or_default();
    let folder = home.join("Library/Application Support/Eskop");
    let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder);
    folder
}

/// The type of the files with this extension.
pub fn content_type(extension: &str) -> String {
    let kind = UTType::typeWithFilenameExtension(&NSString::from_str(extension));
    let kind = kind.and_then(|kind| kind.preferredMIMEType());
    kind.map_or("application/octet-stream".into(), |kind| kind.to_string())
}

/// What protects the passwords. It is kept by the keychain of the person.
fn key() -> Result<Vec<u8>, String> {
    const NOT_FOUND: i32 = -25300;
    static KEY: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    let mut known = KEY.lock().unwrap();
    if known.is_empty() {
        *known = match get_generic_password(APP_ID, "Eskop") {
            Ok(key) => key,
            Err(e) if e.code() == NOT_FOUND => {
                let key = random::<32>();
                set_generic_password(APP_ID, "Eskop", &key).map_err(|e| e.to_string())?;
                key.into()
            }
            Err(e) => return Err(e.to_string()),
        };
    }
    Ok(known.clone())
}

/// Only this person, on this Mac, can decrypt it.
pub fn encrypt(text: &str) -> Result<Vec<u8>, String> {
    seal(&key()?, text)
}

pub fn decrypt(secret: &[u8]) -> Result<String, String> {
    unseal(&key()?, secret)
}

#[link(name = "resolv")]
unsafe extern "C" {
    #[link_name = "res_9_query"]
    fn res_query(
        name: *const c_char,
        class: c_int,
        kind: c_int,
        answer: *mut u8,
        size: c_int,
    ) -> c_int;
}

/// The server that receives the mail of a domain.
pub fn mail_server(domain: &str) -> Option<String> {
    const INTERNET: c_int = 1;
    const MX: c_int = 15;
    let domain = CString::new(domain).ok()?;
    let mut answer = [0; 4096];
    let size = answer.len() as c_int;
    let size = unsafe { res_query(domain.as_ptr(), INTERNET, MX, answer.as_mut_ptr(), size) };
    dns::first_mail_server(answer.get(..usize::try_from(size).ok()?)?)
}

fn startup_file() -> PathBuf {
    let home = std::env::home_dir().unwrap_or_default();
    home.join("Library/LaunchAgents").join(format!("{APP_ID}.plist"))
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
    let exe = exe.display().to_string().replace('&', "&amp;").replace('<', "&lt;");
    let entry = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{APP_ID}</string>
  <key>ProgramArguments</key><array><string>{exe}</string><string>--hidden</string></array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"#
    );
    let _ = file.parent().map(std::fs::create_dir_all);
    std::fs::write(file, entry).is_ok()
}
