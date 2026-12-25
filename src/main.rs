//! Eskop reads and sends the email of several accounts, and waits for news in the system tray.
//!
//! `--folder <folder>` keeps the settings and the mail in another place. `--hidden` starts in the
//! tray. `--log` writes what goes wrong beside the settings.
#![windows_subsystem = "windows"]

mod account;
mod command;
mod config;
mod date;
mod i18n;
mod message;
mod oauth;
mod page;
mod send;
mod shared;
mod shell;
mod store;
mod sync;
mod theme;
mod update;

use command::{Command, NewAccount};
use config::Config;
use i18n::with;
use maud::Html;
use shared::{Event, Shared};
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::num::NonZeroIsize;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, OnceLock};
use store::{Folder, Place, Query, Role, Search, Store};
use sync::Job;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::CreateSolidBrush;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Shell::NIN_BALLOONUSERCLICK;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};
use wry::WebViewBuilderExtWindows;
use wry::http::Response;
use wry::raw_window_handle::{HandleError, HasWindowHandle, Win32WindowHandle, WindowHandle};
use wry::{DragDropEvent, NewWindowResponse, WebContext, WebView, WebViewBuilder};

const WM_TRAY: u32 = WM_APP;
pub const WM_EVENT: u32 = WM_APP + 1;
const WM_COMMANDS: u32 = WM_APP + 2;
const WM_ALREADY_OPEN: u32 = WM_APP + 3;

/// After this long hidden, the page is put away to save memory.
const PUT_AWAY_TIMER: usize = 1;
const PUT_AWAY_AFTER_MS: u32 = 30_000;

/// How many conversations the list shows at first, and each time more are asked for.
pub const PAGE: u32 = 50;

const WINDOW_CLASS: PCWSTR = w!("EskopWindow");
const ORIGIN: &str = "http://eskop.localhost/";

/// Turns off what the page has no use for. While developing, tools can connect to the page.
const BROWSER_OPTIONS: &str = if cfg!(debug_assertions) {
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port=9333"
} else {
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection"
};

static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// What the page asked for and is not done yet.
    static COMMANDS: RefCell<Vec<Command>> = const { RefCell::new(Vec::new()) };
}

/// What the window is showing.
#[derive(Clone)]
pub struct View {
    /// None for all of them together.
    pub account: Option<i64>,
    pub place: Place,
    pub search: Search,
    pub limit: u32,
    /// The message whose conversation is open.
    pub open: Option<i64>,
    pub errors: page::Errors,
}

impl Default for View {
    fn default() -> Self {
        View {
            account: None,
            place: Place::Role(Role::Inbox),
            search: Search::default(),
            limit: PAGE,
            open: None,
            errors: page::Errors::new(),
        }
    }
}

impl View {
    pub fn role(&self, store: &Store) -> Option<Role> {
        match self.place {
            _ if !self.search.is_empty() => None,
            Place::Role(role) => Some(role),
            Place::Folder(id) => store.folder(id)?.role,
            Place::Starred | Place::Label(_) => None,
        }
    }

    pub fn query(&self, c: &Config) -> Query<'_> {
        Query {
            account: self.account,
            place: self.place,
            search: &self.search,
            order: c.order,
            grouped: c.conversations,
            limit: self.limit,
        }
    }

    /// The folders that the list comes from.
    pub fn folders(&self, store: &Store) -> Vec<Folder> {
        let accounts =
            store.accounts().into_iter().filter(|a| self.account.is_none_or(|id| id == a.id));
        let folders = accounts.flat_map(|a| store.folders(a.id));
        let is_shown = |f: &Folder| match self.place {
            Place::Role(role) => f.role == Some(role),
            Place::Folder(id) => f.id == id,
            Place::Starred | Place::Label(_) => f.role == Some(Role::Inbox),
        };
        folders.filter(is_shown).collect()
    }

    pub fn folders_to_complete(&self, store: &Store) -> Vec<Folder> {
        self.folders(store).into_iter().filter(|f| !f.complete).collect()
    }
}

struct App {
    window: HWND,
    shared: Arc<Shared>,
    config_path: PathBuf,
    exe: PathBuf,
    tray: shell::Tray,
    view: View,
    /// None while the window is hidden for long.
    page: Option<WebView>,
    /// What each region of the page has now.
    shown: HashMap<&'static str, String>,
    /// The threads that work for each account.
    jobs: HashMap<i64, Sender<Job>>,
    /// The folders that the refresh button is waiting for.
    refreshing: HashSet<i64>,
    new_account: NewAccount,
    is_writing: bool,
    /// How many messages the open conversation had when it was shown.
    messages_shown: usize,
    /// A draft that opens as soon as it is downloaded.
    draft_to_open: Option<i64>,
}

impl App {
    fn script(&self, script: &str) {
        if let Some(page) = &self.page {
            let _ = page.evaluate_script(script);
        }
    }

    fn show(&mut self, region: &'static str, html: String) {
        if self.page.is_some() && self.shown.get(region) != Some(&html) {
            let text = serde_json::to_string(&html).unwrap_or_default();
            self.script(&format!("show('{region}', {text})"));
            self.shown.insert(region, html);
        }
    }

    fn show_dialog(&mut self, html: Html) {
        self.shown.remove("dialog"); // the page closes it by itself
        self.show("dialog", html.into_string());
    }

    fn toast(&self, text: &str) {
        self.script(&format!("toast({})", serde_json::to_string(text).unwrap_or_default()));
    }

    /// Follows the settings of the theme and the sizes.
    fn restyle(&self) {
        let c = self.shared.config();
        shell::use_dark_title(self.window, theme::current(&c).is_dark);
        if let Some(page) = &self.page {
            let _ = page.zoom(c.zoom as f64 / 100.0);
        }
        self.script(&format!("restyle({})", c.reading_pane));
    }

    /// Writes the whole page again, such as after the language changes.
    fn reload(&mut self) {
        self.shown.clear();
        self.is_writing = false;
        if let Some(page) = &self.page {
            let _ = page.load_url(ORIGIN);
        }
        self.update_tray();
    }

    /// Brings the lists and the tray in line with the store.
    fn refresh(&mut self) {
        if self.page.is_some() {
            self.show("sidebar", page::sidebar(&self.shared, &self.view).into_string());
            self.show("list", page::list(&self.shared, &self.view).into_string());
        }
        self.update_tray();
    }

    fn show_refreshing(&self) {
        self.script(&format!("showRefreshing({})", !self.refreshing.is_empty()));
    }

    fn messages_in_reader(&self) -> usize {
        let open = self.view.open.and_then(|id| self.shared.store.message(id));
        open.map_or(0, |m| self.shared.opened_with(&m).len())
    }

    fn show_reader(&mut self) {
        self.messages_shown = self.messages_in_reader();
        self.show("reader", page::reader(&self.shared, &self.view).into_string());
        self.script(&format!("showReader({})", self.view.open.is_some()));
    }

    /// Shows another place, from the top.
    fn show_place(&mut self) {
        self.refresh();
        self.show_reader();
        let search = page::search_box(&self.view, self.shared.texts());
        self.show("search-box", search.into_string());
        self.script("goToTop()");
    }

    fn update_tray(&mut self) {
        let store = &self.shared.store;
        let unread = store.unread();
        let accounts = store.accounts().into_iter();
        let inboxes = accounts.filter_map(|a| store.folder_with(a.id, Role::Inbox));
        let count: u32 = inboxes.filter_map(|f| unread.get(&f.id)).sum();
        let tip = match count {
            0 => "Eskop".into(),
            _ => format!("Eskop: {}", with(self.shared.texts().unread, count)),
        };
        self.tray.show(count > 0, &tip);
    }

    fn start_account(&mut self, account: i64) {
        self.jobs.insert(account, sync::start(&self.shared, account));
    }

    fn on_event(&mut self, event: Event) {
        let t = self.shared.texts();
        match event {
            Event::Changed => {} // everything is refreshed after the events
            Event::NewMail { count, from, subject } => {
                let is_in_front = unsafe { GetForegroundWindow() } == self.window;
                if self.shared.config().notifications && !is_in_front {
                    match count {
                        1 => self.tray.balloon(&from, &subject),
                        _ => self.tray.balloon("Eskop", &with(t.new_messages, count)),
                    }
                }
            }
            Event::Connection { account, error } => {
                match error {
                    Some(error) => self.view.errors.insert(account, error),
                    None => self.view.errors.remove(&account),
                };
            }
            Event::Synced(folder) => {
                self.refreshing.remove(&folder);
                self.show_refreshing();
            }
            Event::Downloaded(id) => {
                if self.draft_to_open == Some(id) {
                    self.draft_to_open = None;
                    self.edit_draft(id);
                }
                self.show_reader();
            }
            Event::Failed(error) => self.toast(&with(t.failed, error)),
            Event::Found(found) => {
                self.new_account.user = found.user;
                self.new_account.imap = found.imap;
                self.new_account.smtp = found.smtp;
                self.new_account.auth = found.provider.unwrap_or_default();
                self.ask_to_sign_in("");
            }
            Event::Added(Ok(account)) => {
                self.start_account(account);
                self.show_dialog(Html::from_already_escaped(String::new()));
                self.toast(&with(t.account_added, &self.new_account.email));
            }
            Event::Added(Err(error)) => self.ask_to_sign_in(&error),
            Event::Update(Ok(Some(version))) => self.show_dialog(page::new_version(&version, t)),
            Event::Update(Ok(None)) => self.toast(t.up_to_date),
            Event::Update(Err(error)) => self.toast(&with(t.failed, error)),
            Event::Sent(Ok(())) => {
                self.close_writing();
                self.toast(t.message_sent);
            }
            Event::DraftSaved(Ok(())) => {
                self.close_writing();
                self.toast(t.draft_saved);
            }
            Event::Sent(Err(error)) | Event::DraftSaved(Err(error)) => {
                self.script("unlock()");
                self.toast(&with(t.failed, error));
            }
        }
    }

    fn ask_to_sign_in(&mut self, error: &str) {
        // The servers tell whether it is Google or Microsoft, also after a password was tried.
        let provider = match self.new_account.imap.host.as_str() {
            "imap.gmail.com" => Some(account::Auth::Google),
            "outlook.office365.com" => Some(account::Auth::Microsoft),
            _ => None,
        };
        let (config, t) = (self.shared.config(), self.shared.texts());
        self.show_dialog(page::sign_in(&self.new_account, provider, error, &config, t));
    }
}

/// Runs `f` with the app, unless it is closed or already in use.
fn with_app<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|app| app.try_borrow_mut().ok()?.as_mut().map(f))
}

/// Carries out what the page asked for and what the threads told.
fn catch_up() {
    with_app(|app| {
        while let Some(command) = COMMANDS.with(|c| c.borrow_mut().pop()) {
            app.run_command(command);
        }
        let events = app.shared.take_events();
        if !events.is_empty() {
            events.into_iter().for_each(|event| app.on_event(event));
            app.refresh();
            match app.messages_in_reader() {
                0 if app.view.open.is_some() => app.close_conversation(), // deleted elsewhere
                count if count != app.messages_shown => app.show_reader(),
                _ => {}
            }
        }
    });
}

struct Window(HWND);

impl HasWindowHandle for Window {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let id = NonZeroIsize::new(self.0.0 as isize).ok_or(HandleError::Unavailable)?;
        Ok(unsafe { WindowHandle::borrow_raw(Win32WindowHandle::new(id).into()) })
    }
}

/// Shows the window, with a new page if the last one was put away.
fn show_window(window: HWND) {
    let _ = unsafe { KillTimer(Some(window), PUT_AWAY_TIMER) };
    unsafe {
        let command = if IsIconic(window).as_bool() { SW_RESTORE } else { SW_SHOW };
        let _ = ShowWindow(window, command);
        let _ = SetForegroundWindow(window);
    }
    // Making a page handles messages, so the app must not be borrowed.
    let needed = with_app(|app| {
        app.page.is_none().then(|| (app.shared.clone(), app.config_path.with_extension("web")))
    });
    let Some(Some((shared, folder))) = needed else {
        with_app(|app| app.page.as_ref().map(|page| page.focus()));
        return;
    };
    match make_page(window, shared.clone(), &folder) {
        Ok(page) => {
            with_app(|app| {
                app.shown.clear();
                app.page = Some(page);
                app.restyle();
            });
        }
        Err(e) => show_error(&with(shared.texts().launch_failed, e)),
    }
}

fn make_page(window: HWND, shared: Arc<Shared>, folder: &Path) -> wry::Result<WebView> {
    let mut options = BROWSER_OPTIONS.to_string();
    if !shared.config().hardware_acceleration {
        options += " --disable-gpu";
    }
    let mut context = WebContext::new(Some(folder.into()));
    WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("eskop".into(), move |_, request| {
            let (view, is_maximized) =
                with_app(|app| (app.view.clone(), unsafe { IsZoomed(app.window) }.as_bool()))
                    .unwrap_or_default();
            let address = request.uri();
            let query = address.query().unwrap_or_default();
            let response = page::respond(address.path(), query, &shared, &view, is_maximized);
            let (kind, rules, contents) = response.unwrap_or_default();
            Response::builder()
                .status(if kind.is_empty() { 404 } else { 200 })
                .header("Content-Type", kind)
                .header("Content-Security-Policy", rules)
                .header("X-Content-Type-Options", "nosniff")
                .header("Referrer-Policy", "no-referrer")
                .header("Cache-Control", "no-store")
                .body(Cow::Owned(contents))
                .unwrap_or_default()
        })
        .with_ipc_handler(move |request| {
            // Carried out later, because a window cannot be opened from here.
            if let Ok(command) = serde_json::from_str(request.body()) {
                COMMANDS.with(|c| c.borrow_mut().insert(0, command));
                let _ = unsafe { PostMessageW(Some(window), WM_COMMANDS, WPARAM(0), LPARAM(0)) };
            } else {
                debug_assert!(false, "{}", request.body());
            }
        })
        .with_drag_drop_handler(|event| {
            if let DragDropEvent::Drop { paths, .. } = event {
                with_app(|app| app.add_files(paths));
            }
            true
        })
        .with_navigation_handler(|address| address.starts_with(ORIGIN))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_download_started_handler(|_, _| false)
        .with_additional_browser_args(options)
        .with_browser_accelerator_keys(cfg!(debug_assertions))
        .with_devtools(cfg!(debug_assertions))
        .with_url(ORIGIN)
        .build(&Window(window))
}

fn show_tray_menu(window: HWND) {
    let Some(t) = with_app(|app| app.shared.texts()) else {
        return;
    };
    match shell::menu(window, &[t.open, t.write, t.exit]) {
        Some(0) => show_window(window),
        Some(1) => {
            show_window(window);
            COMMANDS.with(|c| c.borrow_mut().insert(0, Command::Write));
            let _ = unsafe { PostMessageW(Some(window), WM_COMMANDS, WPARAM(0), LPARAM(0)) };
        }
        Some(_) => {
            let is_writing = with_app(|app| app.is_writing).unwrap_or(false);
            if !is_writing || shell::confirm(window, t.exit_question) {
                let _ = unsafe { DestroyWindow(window) };
            }
        }
        None => {}
    }
}

unsafe extern "system" fn window_proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_EVENT | WM_COMMANDS => catch_up(),
        WM_TRAY => match lp.0 as u32 {
            WM_RBUTTONUP | WM_CONTEXTMENU => show_tray_menu(window),
            WM_LBUTTONUP | NIN_BALLOONUSERCLICK => show_window(window),
            _ => {}
        },
        WM_ALREADY_OPEN => show_window(window),
        // Goes on in the tray.
        WM_CLOSE => unsafe {
            let _ = ShowWindow(window, SW_HIDE);
            SetTimer(Some(window), PUT_AWAY_TIMER, PUT_AWAY_AFTER_MS, None);
        },
        WM_TIMER if wp.0 == PUT_AWAY_TIMER => {
            with_app(|app| {
                if !app.is_writing {
                    let _ = unsafe { KillTimer(Some(window), PUT_AWAY_TIMER) };
                    app.page = None;
                }
            });
        }
        // The page has a title bar of its own, so the one of Windows leaves its space to it.
        WM_NCCALCSIZE => unsafe {
            let area = lp.0 as *mut RECT;
            let top = (*area).top;
            DefWindowProcW(window, msg, wp, lp);
            (*area).top = top;
            if IsZoomed(window).as_bool() {
                // The edges of a maximized window are outside the screen.
                let dpi = GetDpiForWindow(window);
                (*area).top += GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi)
                    + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
            }
        },
        WM_SIZE => {
            let is_maximized = wp.0 as u32 == SIZE_MAXIMIZED;
            with_app(|app| app.script(&format!("showMaximized({is_maximized})")));
        }
        WM_GETMINMAXINFO => {
            let scale = unsafe { GetDpiForWindow(window) }.max(96) as i32;
            let limits = unsafe { &mut *(lp.0 as *mut MINMAXINFO) };
            limits.ptMinTrackSize = POINT { x: 760 * scale / 96, y: 480 * scale / 96 };
        }
        WM_DPICHANGED => {
            let r = unsafe { *(lp.0 as *const RECT) };
            let flags = SWP_NOZORDER | SWP_NOACTIVATE;
            let (width, height) = (r.right - r.left, r.bottom - r.top);
            let _ = unsafe { SetWindowPos(window, None, r.left, r.top, width, height, flags) };
        }
        WM_SETTINGCHANGE => {
            with_app(|app| app.restyle());
        }
        WM_DESTROY => {
            let app = APP.with(|app| app.take());
            if let Some(app) = app {
                app.tray.remove();
            }
            unsafe { PostQuitMessage(0) };
        }
        _ if Some(&msg) == TASKBAR_CREATED.get() => {
            with_app(|app| app.tray.add());
        }
        _ => return unsafe { DefWindowProcW(window, msg, wp, lp) },
    }
    LRESULT(0)
}

fn show_error(text: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(text), w!("Eskop"), MB_ICONERROR) };
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let exe = std::env::current_exe().unwrap_or_default();
    // winget opens the program through a link that is in another folder.
    let exe = std::fs::read_link(&exe).unwrap_or(exe);
    let mut folder = exe.parent().unwrap_or(Path::new("")).to_path_buf();
    let mut uses_own_folder = true;
    let (mut hidden, mut logging) = (false, false);
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--log" {
            logging = true;
        } else if arg == "--hidden" {
            hidden = true;
        } else if arg == "--folder"
            && let Some(path) = args.next()
        {
            folder = path.into();
            uses_own_folder = false;
        }
    }

    unsafe {
        let _single_instance = CreateMutexW(None, false, w!("Eskop.SingleInstance"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(other) = FindWindowW(WINDOW_CLASS, None) {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                let _ = PostMessageW(Some(other), WM_ALREADY_OPEN, WPARAM(0), LPARAM(0));
            }
            return Ok(());
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;

        let store = Store::open(&folder.join("eskop.db"))?;
        let config_path = folder.join("eskop.ini");
        let log = logging.then(|| File::create(config_path.with_extension("log")).ok()).flatten();

        let instance = GetModuleHandleW(None)?;
        let config = Config::load(&config_path);
        // What shows while the page is not ready. Windows has red and blue the other way around.
        let background = theme::current(&config).surface.swap_bytes() >> 8;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: WINDOW_CLASS,
            hIcon: LoadIconW(Some(instance.into()), PCWSTR(1 as _)).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: CreateSolidBrush(COLORREF(background)),
            ..Default::default()
        });
        let _ = TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        let scale = GetDpiForSystem() as i32;
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            WINDOW_CLASS,
            w!("Eskop"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1200 * scale / 96,
            760 * scale / 96,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        shell::use_dark_title(window, theme::current(&config).is_dark);

        let shared = Arc::new(Shared::new(store, config, folder, window, log));
        APP.set(Some(App {
            window,
            shared,
            config_path,
            exe,
            tray: shell::Tray::new(window, WM_TRAY)?,
            view: View::default(),
            page: None,
            shown: HashMap::new(),
            jobs: HashMap::new(),
            refreshing: HashSet::new(),
            new_account: NewAccount::default(),
            is_writing: false,
            messages_shown: 0,
            draft_to_open: None,
        }));
        with_app(|app| {
            for account in app.shared.store.accounts() {
                app.start_account(account.id);
            }
            app.update_tray();
            // If the program was moved, this corrects its place in the startup list.
            if uses_own_folder && shell::starts_with_windows() {
                shell::set_start_with_windows(true, &app.exe);
            }
        });
        if !hidden {
            show_window(window);
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        show_error(&with(i18n::language("auto").launch_failed, e));
    }
}
