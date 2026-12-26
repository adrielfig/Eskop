//! Eskop reads and sends the email of several accounts, and waits for news in the system tray.
//!
//! `--folder <folder>` keeps the settings and the mail in another place. `--hidden` starts in the
//! tray. `--log` writes what goes wrong beside the settings.

// A phone has no tray, and protects the passwords by itself.
#![cfg_attr(target_os = "android", allow(dead_code))]

mod account;
mod command;
mod config;
mod date;
mod i18n;
mod message;
mod oauth;
mod owl;
mod page;
mod send;
mod shared;
#[cfg_attr(windows, path = "shell/windows.rs")]
#[cfg_attr(target_os = "linux", path = "shell/linux.rs")]
#[cfg_attr(target_os = "macos", path = "shell/mac.rs")]
#[cfg_attr(target_os = "android", path = "shell/android.rs")]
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
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use store::{Folder, Place, Query, Role, Search, Store};
use sync::Job;

/// How many conversations the list shows at first, and each time more are asked for.
pub const PAGE: u32 = 50;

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
    window: shell::Window,
    shared: Arc<Shared>,
    config_path: PathBuf,
    exe: PathBuf,
    tray: shell::Tray,
    view: View,
    /// None while the window is hidden for long.
    page: Option<shell::Page>,
    /// The page is complete and can be changed. Before that, it already comes with what is new.
    is_ready: bool,
    write_when_ready: bool,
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
        if let Some(page) = &self.page
            && self.is_ready
        {
            let _ = page.evaluate_script(script);
        }
    }

    fn show(&mut self, region: &'static str, html: String) {
        if self.is_ready && self.shown.get(region) != Some(&html) {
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
        self.window.follow_theme(&theme::current(&c));
        if let Some(page) = &self.page {
            let _ = page.zoom(c.zoom as f64 / 100.0);
        }
        self.script(&format!("restyle({})", c.reading_pane));
    }

    /// Writes the whole page again, such as after the language changes.
    fn reload(&mut self) {
        self.script("location.reload()");
        self.shown.clear();
        self.is_ready = false;
        self.is_writing = false;
        self.update_tray();
    }

    /// Brings the lists and the tray in line with the store.
    fn refresh(&mut self) {
        if self.is_ready {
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
        let t = self.shared.texts();
        self.tray.show(count > 0, &tip, [t.open, t.write, t.exit]);
    }

    fn start_account(&mut self, account: i64) {
        self.jobs.insert(account, sync::start(&self.shared, account));
    }

    fn on_event(&mut self, event: Event) {
        let t = self.shared.texts();
        match event {
            Event::Changed => {} // everything is refreshed after the events
            Event::NewMail { account, count, from, subject } => {
                if self.shared.config().notifications && !self.window.is_in_front() {
                    let account = self.shared.store.account(account);
                    let address = account.map(|a| a.email).unwrap_or_default();
                    match count {
                        1 => self.tray.balloon(&from, &subject, &address),
                        _ => self.tray.balloon("Eskop", &with(t.new_messages, count), &address),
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
                let is_new = !self.jobs.contains_key(&account);
                self.start_account(account);
                self.show_dialog(Html::from_already_escaped(String::new()));
                if is_new {
                    self.toast(&with(t.account_added, &self.new_account.email));
                } else {
                    self.toast(t.connected);
                }
            }
            Event::Added(Err(error)) => self.ask_to_sign_in(&error),
            Event::Update(Ok(Some(version))) => self.show_dialog(page::new_version(&version, t)),
            Event::Update(Ok(None)) => self.toast(t.up_to_date),
            Event::Update(Err(error)) => self.toast(&with(t.failed, error)),
            Event::NewVersion { version, is_installed: true } => {
                self.tray.balloon("Eskop", &with(t.update_installed, version), "");
            }
            Event::NewVersion { version, .. } => {
                self.tray.balloon("Eskop", &with(t.new_version, version), "");
            }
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
        let title = self.sign_in_title();
        self.show_dialog(page::sign_in(title, &self.new_account, provider, error, &config, t));
    }

    fn sign_in_title(&self) -> &'static str {
        let t = self.shared.texts();
        let is_known =
            self.shared.store.accounts().iter().any(|a| a.email == self.new_account.email);
        if is_known { t.edit_account } else { t.add_account }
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

/// Shows the window, with a new page if the last one was put away.
fn show_window() {
    let Some(window) = with_app(|app| app.window.clone()) else {
        return;
    };
    window.show();
    // Making a page handles messages, so the app must not be borrowed.
    let needed = with_app(|app| {
        app.page.is_none().then(|| (app.shared.clone(), app.config_path.with_extension("web")))
    });
    let Some(Some((shared, folder))) = needed else {
        with_app(|app| app.page.as_ref().map(|page| page.focus()));
        return;
    };
    match shell::make_page(&window, shared.clone(), &folder) {
        Ok(page) => {
            with_app(|app| {
                app.shown.clear();
                app.page = Some(page);
                app.restyle();
            });
        }
        Err(e) => shell::show_error(&with(shared.texts().launch_failed, e)),
    }
}

/// Frees the memory of the page, when the window is hidden for long. Says if it could.
fn put_page_away() -> bool {
    let put_away = with_app(|app| {
        if !app.is_writing {
            app.page = None;
            app.is_ready = false;
        }
        !app.is_writing
    });
    put_away.unwrap_or(false)
}

/// What the page asked for, written as JSON. It is done later, because a window cannot be opened
/// while the page is calling.
fn receive(text: &str, shared: &Shared) {
    if let Ok(command) = serde_json::from_str(text) {
        COMMANDS.with(|c| c.borrow_mut().insert(0, command));
        shared.wake();
    } else {
        debug_assert!(false, "{text}");
    }
}

/// The person chose one of the lines of the menu of the tray.
fn on_tray_choice(choice: usize) {
    let app = |app: &mut App| (app.window.clone(), app.shared.clone(), app.is_writing);
    let Some((window, shared, is_writing)) = with_app(app) else {
        return;
    };
    match choice {
        0 => show_window(),
        1 => {
            show_window();
            with_app(|app| match app.is_ready {
                true => app.run_command(Command::Write),
                false => app.write_when_ready = true,
            });
        }
        _ if !is_writing || window.confirm(shared.texts().exit_question) => window.quit(),
        _ => {}
    }
}

/// How the program was started.
struct Start {
    exe: PathBuf,
    folder: PathBuf,
    uses_own_folder: bool,
    is_hidden: bool,
    is_logging: bool,
    config: Config,
}

#[cfg(not(target_os = "android"))] // there, `shell` makes it
impl Start {
    fn new() -> Self {
        let exe = std::env::current_exe().unwrap_or_default();
        // winget opens the program through a link that is in another folder.
        let exe = std::fs::read_link(&exe).unwrap_or(exe);
        let mut folder = shell::data_folder(&exe);
        let mut uses_own_folder = true;
        let (mut is_hidden, mut is_logging) = (false, false);
        let mut args = std::env::args_os().skip(1);
        while let Some(arg) = args.next() {
            if arg == "--log" {
                is_logging = true;
            } else if arg == "--hidden" {
                is_hidden = true;
            } else if arg == "--folder"
                && let Some(path) = args.next()
            {
                folder = path.into();
                uses_own_folder = false;
            }
        }
        let config = Config::load(&folder.join("eskop.ini"));
        Start { exe, folder, uses_own_folder, is_hidden, is_logging, config }
    }
}

/// Called when the window and the icon in the tray exist.
fn open(start: Start, window: shell::Window, tray: shell::Tray) -> Result<(), Box<dyn Error>> {
    let store = Store::open(&start.folder.join("eskop.db"))?;
    let config_path = start.folder.join("eskop.ini");
    let log = start.is_logging.then(|| File::create(config_path.with_extension("log")).ok());
    let waker = Box::new(window.waker());
    let shared = Shared::new(store, start.config, start.folder, waker, log.flatten());
    APP.set(Some(App {
        window,
        shared: Arc::new(shared),
        config_path,
        exe: start.exe,
        tray,
        view: View::default(),
        page: None,
        is_ready: false,
        write_when_ready: false,
        shown: HashMap::new(),
        jobs: HashMap::new(),
        refreshing: HashSet::new(),
        new_account: NewAccount::default(),
        is_writing: false,
        messages_shown: 0,
        draft_to_open: None,
    }));
    with_app(|app| {
        app.restyle();
        for account in app.shared.store.accounts() {
            app.start_account(account.id);
        }
        app.update_tray();
        let (shared, exe) = (app.shared.clone(), app.exe.clone());
        std::thread::spawn(move || update::follow(&shared, &exe));
        // If the program was moved, this corrects its place in the startup list.
        if start.uses_own_folder && shell::starts_with_computer() {
            shell::set_start_with_computer(true, &app.exe);
        }
    });
    if !start.is_hidden {
        show_window();
    }
    Ok(())
}

/// Android starts in `shell`, by itself.
#[cfg(not(target_os = "android"))]
pub fn main() {
    if let Err(e) = shell::run(Start::new()) {
        shell::show_error(&with(i18n::language("auto").launch_failed, e));
    }
}
