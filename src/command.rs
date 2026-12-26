//! What each choice in the window does.
//!
//! To add an option, add a [`Command`], show it in `page.rs` and carry it out in `run_command`.

use crate::account::{self, Account, Auth, Security, Server};
use crate::config::{Config, font_name, parse_color};
use crate::i18n::with;
use crate::message::{self, Original};
use crate::send::{self, Draft, DraftFile, File, Source};
use crate::shared::{Event, Shared};
use crate::store::{Message, Order, Place, Role, Search};
use crate::sync::{self, Job};
use crate::{App, PAGE, View, date, oauth, page, shell, update};
use maud::Html;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Command {
    /// The page finished loading.
    Ready,
    Go {
        account: Option<i64>,
        place: Place,
    },
    Search(Search),
    More,
    Refresh,
    Open {
        id: i64,
    },
    Back,

    Archive {
        ids: Vec<i64>,
    },
    Delete {
        ids: Vec<i64>,
    },
    /// Without the rest of the conversation.
    DeleteOne {
        id: i64,
    },
    Spam {
        ids: Vec<i64>,
    },
    NotSpam {
        ids: Vec<i64>,
    },
    MoveTo {
        ids: Vec<i64>,
        folder: i64,
    },
    Read {
        ids: Vec<i64>,
        seen: bool,
    },
    Star {
        ids: Vec<i64>,
        on: bool,
    },
    /// Gives the label to all of them, or takes it if they all have it.
    Label {
        ids: Vec<i64>,
        label: i64,
    },
    Menu {
        id: i64,
        is_in_reader: bool,
    },
    SaveMessage {
        id: i64,
    },
    ViewOriginal {
        id: i64,
    },
    AlwaysShowImages,
    SaveFile {
        id: i64,
        part: usize,
    },
    OpenLink {
        url: String,
    },

    Minimize,
    Maximize,
    Restore,
    Close,
    Drag,
    ResizeFromTop,

    Write,
    Reply {
        id: i64,
        all: bool,
    },
    Forward {
        id: i64,
    },
    EditDraft {
        id: i64,
    },
    AddFiles,
    Suggest {
        text: String,
    },
    Send {
        draft: Draft,
    },
    SaveDraft {
        draft: Draft,
    },
    CloseWriting,
    Discard {
        draft: Option<i64>,
    },

    Settings {
        section: String,
    },
    SaveSettings(NewSettings),
    CheckUpdates,
    PickBackground,
    RemoveBackground,
    EditLabel {
        id: Option<i64>,
        ids: Vec<i64>,
    },
    SaveLabel {
        id: Option<i64>,
        ids: Vec<i64>,
        name: String,
        #[serde(deserialize_with = "number")]
        color: u32,
    },
    RemoveLabel {
        id: i64,
    },
    AddAccount,
    /// The domain is empty for an own one.
    FindServers {
        user: String,
        domain: String,
        own_domain: String,
        name: String,
    },
    Connect(NewAccount),
    EditAccount {
        id: i64,
    },
    SignInAgain {
        id: i64,
    },
    SaveAccount {
        id: i64,
        name: String,
        #[serde(deserialize_with = "number")]
        color: u32,
    },
    RemoveAccount {
        id: i64,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NewSettings {
    language: String,
    notifications: bool,
    keep_connected: bool,
    auto_update: bool,
    remote_images: bool,
    hardware_acceleration: bool,
    start_with_computer: bool,
    signature: String,
    google_client_id: String,
    google_client_secret: String,
    microsoft_client_id: String,

    theme: String,
    color_background: String,
    color_surface: String,
    color_text: String,
    color_accent: String,
    font: String,
    #[serde(deserialize_with = "number")]
    font_size: u32,
    #[serde(deserialize_with = "number")]
    zoom: u32,
    #[serde(deserialize_with = "number")]
    row_height: u32,
    #[serde(deserialize_with = "number")]
    opacity: u32,
    order: Order,
    conversations: bool,
    list_preview: bool,
    avatars: bool,
    reading_pane: bool,
}

/// An account that is being added.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NewAccount {
    pub email: String,
    pub name: String,
    pub user: String,
    pub auth: Auth,
    pub password: String,
    #[serde(deserialize_with = "server")]
    pub imap: Server,
    #[serde(deserialize_with = "server")]
    pub smtp: Server,
}

/// Fields of the page are always text, so a number comes as text once it was shown.
fn number<'a, D: Deserializer<'a>>(from: D) -> Result<u32, D::Error> {
    let value = serde_json::Value::deserialize(from)?;
    let number = value.as_u64().or_else(|| value.as_str()?.trim().parse().ok());
    Ok(number.and_then(|n| n.try_into().ok()).unwrap_or(0))
}

fn server<'a, D: Deserializer<'a>>(from: D) -> Result<Server, D::Error> {
    #[derive(Deserialize)]
    struct Fields {
        host: String,
        #[serde(deserialize_with = "number")]
        port: u32,
        security: Security,
    }
    let f = Fields::deserialize(from)?;
    let port = f.port.try_into().unwrap_or(0);
    Ok(Server { host: f.host.trim().into(), port, security: f.security })
}

impl App {
    pub fn run_command(&mut self, command: Command) {
        let t = self.shared.texts();
        match command {
            Command::Go { account, place } => {
                let errors = std::mem::take(&mut self.view.errors);
                self.view = View { account, place, errors, ..View::default() };
                self.show_place();
                // The other folders are always kept up to date.
                if let Place::Folder(folder) = place
                    && let Some(folder) = self.shared.store.folder(folder)
                {
                    self.job(folder.account, Job::Sync(folder.id));
                }
            }
            Command::Search(search) => {
                self.view.search = search;
                self.view.limit = PAGE;
                self.view.open = None;
                self.show_place();
            }
            Command::More => self.show_more(),
            Command::Refresh => {
                for folder in self.view.folders(&self.shared.store) {
                    if self.refreshing.insert(folder.id) {
                        self.job(folder.account, Job::Sync(folder.id));
                    }
                }
                self.show_refreshing();
            }
            Command::Open { id } => self.open_conversation(id),
            Command::Back => self.close_conversation(),

            Command::Archive { ids } => {
                self.move_to_role(self.shared.messages(&ids), Role::Archive);
            }
            Command::Spam { ids } => self.move_to_role(self.shared.messages(&ids), Role::Spam),
            Command::NotSpam { ids } => self.move_to_role(self.shared.messages(&ids), Role::Inbox),
            Command::Delete { ids } => self.delete(self.shared.messages(&ids)),
            Command::DeleteOne { id } => {
                self.delete(self.shared.store.message(id).into_iter().collect());
            }
            Command::MoveTo { ids, folder } => {
                if let Some(folder) = self.shared.store.folder(folder) {
                    let messages = self.shared.messages(&ids);
                    self.move_messages(messages, &folder.path);
                }
            }
            Command::Read { ids, seen } => {
                let messages = self.shared.messages(&ids);
                self.mark_seen(&messages, seen);
                if !seen {
                    self.close_conversation();
                }
                self.refresh();
            }
            Command::Star { ids, on } => {
                // A star is given to one message, but taken from the whole conversation.
                let store = &self.shared.store;
                let messages = if on {
                    ids.iter().filter_map(|id| store.message(*id)).collect()
                } else {
                    self.shared.messages(&ids)
                };
                self.check(self.shared.store.set_flagged(&messages, on));
                self.flag(&messages, "\\Flagged", on);
                self.refresh();
                // Only the stars of the reader change, so that it stays where it is.
                for m in messages.iter().filter_map(|m| self.shared.store.message(m.id)) {
                    let star = page::star(&m, t).into_string();
                    let star = serde_json::to_string(&star).unwrap_or_default();
                    self.script(&format!("show('star-{}', {star})", m.id));
                }
            }
            Command::Label { ids, label } => {
                let store = &self.shared.store;
                let messages: Vec<_> = ids.iter().filter_map(|id| store.message(*id)).collect();
                let has_it = |m: &Message| store.labels_of(m).iter().any(|l| l.id == label);
                let on = !messages.iter().all(has_it);
                self.check(store.set_label(label, &messages, on));
                self.refresh();
                self.show_reader();
            }
            Command::Menu { id, is_in_reader } => {
                if let Some(m) = self.shared.store.message(id) {
                    self.shown.remove("context"); // the page closes it by itself
                    let menu = page::menu(&m, is_in_reader, &self.shared);
                    self.show("context", menu.into_string());
                }
            }
            Command::SaveMessage { id } => {
                if let (Some(m), Some(raw)) = (self.shared.store.message(id), self.raw(id)) {
                    self.save(&message::safe_name(&format!("{}.eml", m.subject)), &raw);
                }
            }
            Command::ViewOriginal { id } => {
                if let Some(raw) = self.raw(id) {
                    self.show_dialog(page::original(&raw, t));
                }
            }
            Command::AlwaysShowImages => {
                self.change_config(|c| c.remote_images = true);
                self.show_reader();
            }
            Command::SaveFile { id, part } => {
                let raw = self.shared.store.raw(id);
                if let Some((name, _, contents)) = raw.and_then(|r| message::attachment(&r, part)) {
                    self.save(&name, &contents);
                }
            }
            Command::OpenLink { url } => {
                if let Some(to) = url.strip_prefix("mailto:") {
                    let to = to.split('?').next().unwrap_or_default().replace("%40", "@");
                    self.write(Draft { to, ..self.new_draft() });
                } else if url.starts_with("https://") || url.starts_with("http://") {
                    shell::open(&url);
                }
            }

            Command::Minimize => self.window.minimize(),
            Command::Maximize => self.window.maximize(),
            Command::Restore => self.window.restore(),
            Command::Close => self.window.close(),
            Command::Drag => self.window.drag(),
            Command::ResizeFromTop => self.window.resize_from_top(),

            Command::Ready => {
                self.is_ready = true;
                self.refresh();
                self.show_refreshing();
                if std::mem::take(&mut self.write_when_ready) {
                    self.write(self.new_draft());
                }
            }

            Command::Write => self.write(self.new_draft()),
            Command::Reply { id, all } => {
                if let Some((m, original)) = self.original(id) {
                    self.write(self.reply(&m, original, all));
                }
            }
            Command::Forward { id } => {
                if let Some((m, original)) = self.original(id) {
                    self.write(self.forward(&m, original));
                }
            }
            Command::EditDraft { id } => self.edit_draft(id),
            Command::AddFiles => {
                let files = self.window.pick_files();
                self.add_files(files);
            }
            Command::Suggest { text } => {
                let people = self.shared.store.contacts(&text);
                self.show("suggestions", page::suggestions(&people).into_string());
            }
            Command::Send { draft } => self.send(draft),
            Command::SaveDraft { draft } => self.save_draft(draft),
            Command::CloseWriting => self.close_writing(),
            Command::Discard { draft } => {
                if self.window.confirm(t.discard_question) {
                    if let Some(m) = draft.and_then(|id| self.shared.store.message(id)) {
                        self.delete_forever(vec![m]);
                    }
                    self.close_writing();
                }
            }

            Command::Settings { section } => {
                self.show_dialog(page::settings(&self.shared, &section));
            }
            Command::CheckUpdates => {
                self.toast(self.shared.texts().checking_updates);
                let shared = self.shared.clone();
                std::thread::spawn(move || shared.send(Event::Update(update::newer())));
            }
            Command::SaveSettings(new) => self.save_settings(new),
            Command::PickBackground => {
                if let Some(picture) = self.window.pick_image() {
                    self.set_background(Some(&picture));
                }
            }
            Command::RemoveBackground => self.set_background(None),
            Command::EditLabel { id, ids } => {
                let labels = self.shared.store.labels();
                let label = labels.iter().find(|l| Some(l.id) == id);
                self.show_dialog(page::edit_label(label, ids, &self.shared));
            }
            Command::SaveLabel { id, ids, name, color } => {
                if name.trim().is_empty() {
                    return;
                }
                let store = &self.shared.store;
                let messages: Vec<_> = ids.iter().filter_map(|id| store.message(*id)).collect();
                let saved = store.save_label(id, name.trim(), color);
                self.check(saved.and_then(|label| store.set_label(label, &messages, true)));
                self.show_dialog(Html::default());
                self.refresh();
                self.show_reader();
            }
            Command::RemoveLabel { id } => {
                let labels = self.shared.store.labels();
                if let Some(label) = labels.iter().find(|l| l.id == id)
                    && self.window.confirm(&with(t.remove_label_question, &label.name))
                {
                    self.check(self.shared.store.remove_label(id));
                    self.show_dialog(Html::default());
                    self.view = View { errors: self.view.errors.clone(), ..View::default() };
                    self.show_place();
                }
            }
            Command::AddAccount => self.show_dialog(page::ask_address(t)),
            Command::FindServers { user, domain, own_domain, name } => {
                let domain = if domain.is_empty() { own_domain } else { domain };
                let domain = domain.trim().trim_start_matches('@');
                // Some people write the whole address anyway.
                let user = user.trim();
                let email =
                    if user.contains('@') { user.into() } else { format!("{user}@{domain}") };
                self.find_servers(email, name);
            }
            Command::Connect(new) => self.connect(new),
            Command::EditAccount { id } => {
                if let Some(account) = self.shared.store.account(id) {
                    self.show_dialog(page::edit_account(&account, &self.shared));
                }
            }
            Command::SignInAgain { id } => {
                if let Some(a) = self.shared.store.account(id) {
                    self.new_account = NewAccount {
                        email: a.email,
                        name: a.name,
                        user: a.user,
                        auth: a.auth,
                        password: String::new(),
                        imap: a.imap,
                        smtp: a.smtp,
                    };
                    self.ask_to_sign_in("");
                }
            }
            Command::SaveAccount { id, name, color } => {
                if let Some(account) = self.shared.store.account(id) {
                    self.check(self.shared.store.save_look(&account, name.trim(), color));
                    self.show_dialog(page::settings(&self.shared, ""));
                    self.refresh();
                }
            }
            Command::RemoveAccount { id } => self.remove_account(id),
        }
    }

    /// Gives something to do to the thread of an account.
    pub fn job(&self, account: i64, job: Job) {
        if let Some(jobs) = self.jobs.get(&account) {
            let _ = jobs.send(job);
        }
    }

    fn check(&self, result: rusqlite::Result<()>) {
        if let Err(e) = result {
            self.toast(&with(self.shared.texts().failed, e));
        }
    }

    fn show_more(&mut self) {
        let store = &self.shared.store;
        let shown = store.conversations(&self.view.query(&self.shared.config())).len() as u32;
        if shown == self.view.limit {
            self.view.limit += PAGE;
        } else {
            self.view.limit += PAGE;
            for folder in self.view.folders_to_complete(&self.shared.store) {
                self.job(folder.account, Job::Older(folder.id));
            }
            self.toast(self.shared.texts().loading);
        }
        self.refresh();
    }

    fn open_conversation(&mut self, id: i64) {
        let store = &self.shared.store;
        let Some(m) = store.message(id) else {
            return;
        };
        let messages = self.shared.opened_with(&m);
        for m in &messages {
            if store.raw(m.id).is_none() {
                self.job(m.account, Job::Download(m.id));
            }
        }
        self.view.open = Some(id);
        // Shown before they are marked, so that every new message is open.
        self.show_reader();
        let unread: Vec<_> = messages.into_iter().filter(|m| !m.seen).collect();
        if !unread.is_empty() {
            self.mark_seen(&unread, true);
        }
        self.refresh();
    }

    pub fn close_conversation(&mut self) {
        self.view.open = None;
        self.show_reader();
    }

    fn mark_seen(&self, messages: &[Message], seen: bool) {
        self.check(self.shared.store.set_seen(messages, seen));
        self.flag(messages, "\\Seen", seen);
    }

    fn flag(&self, messages: &[Message], flag: &'static str, on: bool) {
        for (account, folder, uids) in self.by_folder(messages) {
            self.job(account, Job::Flag { folder, uids, flag, on });
        }
    }

    /// Account, folder and numbers, which is how the server knows them.
    fn by_folder(&self, messages: &[Message]) -> Vec<(i64, String, Vec<u32>)> {
        let mut folders: BTreeMap<i64, Vec<u32>> = BTreeMap::new();
        for m in messages {
            folders.entry(m.folder).or_default().push(m.uid);
        }
        let folder = |(id, uids)| self.shared.store.folder(id).map(|f| (f.account, f.path, uids));
        folders.into_iter().filter_map(folder).collect()
    }

    fn path_of(&self, account: i64, role: Role) -> String {
        let folders = self.shared.store.folders(account);
        let found = folders.iter().find(|f| f.role == Some(role)).map(|f| f.path.clone());
        found.unwrap_or_else(|| sync::default_path(&folders, role))
    }

    fn move_to_role(&mut self, messages: Vec<Message>, role: Role) {
        let mut accounts: BTreeMap<i64, Vec<Message>> = BTreeMap::new();
        for m in messages {
            accounts.entry(m.account).or_default().push(m);
        }
        for (account, messages) in accounts {
            self.move_messages(messages, &self.path_of(account, role));
        }
    }

    /// The messages leave the list at once, and the server gets to know it meanwhile.
    fn move_messages(&mut self, mut messages: Vec<Message>, to: &str) {
        let folders = self.by_folder(&messages);
        for (account, folder, uids) in folders.into_iter().filter(|(_, path, _)| path != to) {
            self.job(account, Job::Move { folder, uids, to: to.into() });
            let folders = self.shared.store.folders(account);
            if let Some(to) = folders.iter().find(|f| f.path == to) {
                self.job(account, Job::Sync(to.id));
                messages.retain(|m| m.folder != to.id);
            }
        }
        self.check(self.shared.store.remove_messages(&messages));
        self.close_conversation();
        self.refresh();
    }

    fn delete(&mut self, messages: Vec<Message>) {
        let store = &self.shared.store;
        let is_kept = |m: &Message| {
            let role = store.folder(m.folder).and_then(|f| f.role);
            !matches!(role, Some(Role::Trash | Role::Drafts))
        };
        let (kept, forever): (Vec<_>, Vec<_>) = messages.into_iter().partition(is_kept);
        let question = self.shared.texts().delete_question;
        if !forever.is_empty() && !self.window.confirm(question) {
            return;
        }
        if !kept.is_empty() {
            self.move_to_role(kept, Role::Trash);
        }
        if !forever.is_empty() {
            self.delete_forever(forever);
        }
    }

    fn delete_forever(&mut self, messages: Vec<Message>) {
        for (account, folder, uids) in self.by_folder(&messages) {
            self.job(account, Job::Delete { folder, uids });
        }
        self.check(self.shared.store.remove_messages(&messages));
        self.close_conversation();
        self.refresh();
    }

    /// Asks where to, and saves a file that came from a message.
    fn save(&self, name: &str, contents: &[u8]) {
        let t = self.shared.texts();
        let Some(path) = self.window.pick_place_to_save(name) else {
            return;
        };
        match std::fs::write(&path, contents) {
            Ok(()) => {
                shell::mark_as_downloaded(&path);
                self.toast(&with(t.file_saved, path.display()));
            }
            Err(e) => self.toast(&with(t.failed, e)),
        }
    }

    fn new_draft(&self) -> Draft {
        let accounts = self.shared.store.accounts();
        let signature = self.shared.config().signature;
        let signature = message::escape(&signature).replace('\n', "<br>");
        Draft {
            account: self.view.account.or(accounts.first().map(|a| a.id)).unwrap_or(0),
            html: if signature.is_empty() { signature } else { format!("<br><br>{signature}") },
            ..Draft::default()
        }
    }

    fn original(&self, id: i64) -> Option<(Message, Original)> {
        let m = self.shared.store.message(id)?;
        Some((m, message::original(&self.raw(id)?)))
    }

    /// The whole message. If it is not here yet, it is on its way after this.
    fn raw(&self, id: i64) -> Option<Vec<u8>> {
        let raw = self.shared.store.raw(id);
        if raw.is_none()
            && let Some(m) = self.shared.store.message(id)
        {
            self.job(m.account, Job::Download(id));
            self.toast(self.shared.texts().loading);
        }
        raw
    }

    fn reply(&self, m: &Message, original: Original, all: bool) -> Draft {
        let t = self.shared.texts();
        let own = self.shared.store.account(m.account).map(|a| a.email).unwrap_or_default();
        let is_other = |(_, email): &&(String, String)| !email.eq_ignore_ascii_case(&own);
        let join = |people: Vec<&(String, String)>| {
            let people = people.into_iter().map(|(name, email)| message::person(name, email));
            people.collect::<Vec<_>>().join(", ")
        };
        // An answer to what I wrote goes to the same people.
        let is_mine = m.from_email.eq_ignore_ascii_case(&own);
        let to = if is_mine { &original.to } else { &original.reply_to };
        let mut others: Vec<_> = original.cc.iter().filter(is_other).collect();
        if !is_mine {
            others.splice(0..0, original.to.iter().filter(is_other));
        }
        others.retain(|(_, email)| !to.iter().any(|(_, known)| known.eq_ignore_ascii_case(email)));
        let wrote = with(&with(t.on_date_wrote, date::long(m.date, t)), &original.from);
        let draft = self.new_draft();
        Draft {
            account: m.account,
            to: join(to.iter().collect()),
            cc: if all { join(others) } else { String::new() },
            subject: prefixed("Re:", &original.subject),
            html: format!(
                "{}<br><br><div>{}</div><blockquote>{}</blockquote>",
                draft.html,
                message::escape(&wrote),
                original.html
            ),
            references: original.references,
            answers: Some(m.id),
            ..draft
        }
    }

    fn forward(&self, m: &Message, original: Original) -> Draft {
        let t = self.shared.texts();
        let to: Vec<_> = original.to.iter().map(|(n, e)| message::person(n, e)).collect();
        let lines = [
            t.forwarded.to_string(),
            format!("{}: {}", t.from, original.from),
            format!("{}: {}", t.date, date::long(m.date, t)),
            format!("{}: {}", t.subject, original.subject),
            format!("{}: {}", t.to, to.join(", ")),
        ];
        let lines: Vec<_> = lines.iter().map(|line| message::escape(line)).collect();
        let draft = self.new_draft();
        Draft {
            account: m.account,
            subject: prefixed("Fwd:", &original.subject),
            html: format!("{}<br><br>{}<br><br>{}", draft.html, lines.join("<br>"), original.html),
            files: self.files_of(m.id),
            ..draft
        }
    }

    fn files_of(&self, id: i64) -> Vec<DraftFile> {
        let files = self.shared.store.raw(id).map(|raw| message::attachments(&raw));
        let files = files.unwrap_or_default().into_iter();
        files.map(|f| DraftFile { name: f.name, source: Source::Part(id, f.part) }).collect()
    }

    pub fn edit_draft(&mut self, id: i64) {
        let Some((m, o)) = self.original(id) else {
            // It opens once it is here.
            self.draft_to_open = Some(id);
            if let Some(m) = self.shared.store.message(id) {
                self.job(m.account, Job::Download(id));
            }
            return;
        };
        let join = |people: &[(String, String)]| {
            people.iter().map(|(n, e)| message::person(n, e)).collect::<Vec<_>>().join(", ")
        };
        let mut references = o.references;
        references.retain(|id| *id != o.message_id);
        self.write(Draft {
            account: m.account,
            to: join(&o.to),
            cc: join(&o.cc),
            bcc: join(&o.bcc),
            subject: o.subject,
            html: o.html,
            files: self.files_of(id),
            references,
            answers: None,
            draft: Some(id),
        });
    }

    fn write(&mut self, draft: Draft) {
        let t = self.shared.texts();
        if self.shared.store.accounts().is_empty() {
            self.show_dialog(page::ask_address(t));
        } else if self.is_writing {
            self.toast(t.finish_writing);
        } else {
            self.is_writing = true;
            self.show("composer", page::composer(&draft, &self.shared).into_string());
        }
    }

    pub fn close_writing(&mut self) {
        self.is_writing = false;
        self.show("composer", String::new());
    }

    pub fn add_files(&self, files: Vec<PathBuf>) {
        if !self.is_writing {
            return;
        }
        let files: Vec<_> = files
            .iter()
            .filter(|path| path.is_file())
            .map(|path| DraftFile {
                name: path.file_name().unwrap_or_default().to_string_lossy().into(),
                source: Source::Path(path.to_string_lossy().into()),
            })
            .collect();
        self.script(&format!("addFiles({})", serde_json::to_string(&files).unwrap_or_default()));
    }

    fn send(&mut self, draft: Draft) {
        let t = self.shared.texts();
        let problem = match send::wrong_address(&draft) {
            Some(wrong) => Some(with(t.wrong_address, wrong)),
            None if !send::has_recipient(&draft) => Some(t.no_recipient.into()),
            None => None,
        };
        if let Some(problem) = problem {
            self.toast(&problem);
            self.script("unlock()");
            return;
        }
        self.toast(t.sending_now);
        let sent = self.path_of(draft.account, Role::Sent);
        let shared = self.shared.clone();
        let Some(jobs) = self.jobs.get(&draft.account).cloned() else {
            return;
        };
        std::thread::spawn(move || {
            let result = deliver(&shared, &draft, sent, &jobs);
            shared.send(Event::Sent(result));
        });
    }

    fn save_draft(&mut self, draft: Draft) {
        let store = &self.shared.store;
        let old = draft.draft.and_then(|id| store.message(id));
        // Another account cannot replace the draft of this one.
        let replaces = old.filter(|m| m.account == draft.account).map(|m| m.uid);
        let raw = store.account(draft.account).ok_or_else(String::new).and_then(|account| {
            let files = read_files(&self.shared, &draft)?;
            Ok(send::build(&draft, &account, files, true)?.formatted())
        });
        match raw {
            Ok(raw) => {
                let folder = self.path_of(draft.account, Role::Drafts);
                self.job(draft.account, Job::Append { folder, raw, is_draft: true, replaces });
            }
            Err(e) => self.shared.send(Event::DraftSaved(Err(e))),
        }
    }

    fn change_config(&self, change: impl FnOnce(&mut Config)) {
        let mut config = self.shared.config();
        change(&mut config);
        let saved = config.save(&self.config_path);
        *self.shared.config.lock().unwrap() = config;
        if let Err(e) = saved {
            self.toast(&with(self.shared.texts().save_failed, e));
        }
    }

    fn save_settings(&mut self, new: NewSettings) {
        let t = self.shared.texts();
        let or_default = |given: String, default: String| {
            let given = given.trim().to_string();
            if given.is_empty() { default } else { given }
        };
        let default = Config::default();
        let old = self.shared.config();
        let mut colors = old.colors;
        let given = [&new.color_background, &new.color_surface, &new.color_text, &new.color_accent];
        for (color, text) in colors.iter_mut().zip(given) {
            *color = parse_color(text).unwrap_or(*color);
        }
        let config = Config {
            notifications: new.notifications,
            keep_connected: new.keep_connected,
            auto_update: new.auto_update,
            remote_images: new.remote_images,
            hardware_acceleration: new.hardware_acceleration,
            signature: new.signature.replace("\r\n", "\n").trim().into(),
            theme: new.theme,
            colors,
            font: font_name(&new.font),
            font_size: new.font_size,
            zoom: new.zoom,
            row_height: new.row_height,
            background: old.background,
            opacity: new.opacity,
            order: new.order,
            conversations: new.conversations,
            list_preview: new.list_preview,
            avatars: new.avatars,
            reading_pane: new.reading_pane,
            google_client_id: or_default(new.google_client_id, default.google_client_id),
            google_client_secret: or_default(
                new.google_client_secret,
                default.google_client_secret,
            ),
            microsoft_client_id: or_default(new.microsoft_client_id, default.microsoft_client_id),
            language: new.language,
        };
        let is_other_language = config.language != old.language;
        self.change_config(|c| *c = config.within_limits());
        #[cfg(target_os = "android")]
        {
            shell::keep_connected(&self.shared);
            if new.keep_connected && !old.keep_connected {
                shell::ask_to_run_always();
            }
        }
        self.restyle();
        if is_other_language {
            self.reload();
        } else {
            self.refresh();
            self.show_reader();
        }
        if new.start_with_computer != shell::starts_with_computer()
            && !shell::set_start_with_computer(new.start_with_computer, &self.exe)
        {
            self.toast(t.startup_failed);
        }
    }

    /// Keeps a copy of the picture, so that the original can be moved or deleted.
    pub fn set_background(&mut self, picture: Option<&Path>) {
        let folder = &self.shared.folder;
        let mut name = String::new();
        if let Some(picture) = picture {
            let kind = picture.extension().unwrap_or_default().to_string_lossy().to_lowercase();
            // Another name each time, so that the page does not show the last one again.
            name = format!("eskop-{}.{kind}", date::now());
            if let Err(e) = std::fs::copy(picture, folder.join(&name)) {
                self.toast(&with(self.shared.texts().failed, e));
                return;
            }
        }
        let old = self.shared.config().background;
        if old.starts_with("eskop-") {
            let _ = std::fs::remove_file(folder.join(old));
        }
        self.change_config(|c| c.background = name);
        self.restyle();
        self.show_dialog(page::settings(&self.shared, "appearance"));
    }

    fn find_servers(&mut self, email: String, name: String) {
        let t = self.shared.texts();
        let email = email.trim().to_string();
        if email.parse::<lettre::Address>().is_err() {
            self.toast(&with(t.wrong_address, email));
            return;
        }
        self.show_dialog(page::wait(t.add_account, t.looking_for_servers, t));
        self.new_account = NewAccount { email, name: name.trim().into(), ..Default::default() };
        let (shared, email) = (self.shared.clone(), self.new_account.email.clone());
        std::thread::spawn(move || shared.send(Event::Found(account::find(&email))));
    }

    fn connect(&mut self, new: NewAccount) {
        let t = self.shared.texts();
        let text = if new.auth == Auth::Password { t.connecting } else { t.waiting_for_browser };
        self.new_account = new.clone();
        self.new_account.password.clear();
        self.show_dialog(page::wait(self.sign_in_title(), text, t));
        let shared = self.shared.clone();
        std::thread::spawn(move || shared.send(Event::Added(add_account(&shared, new))));
    }

    fn remove_account(&mut self, id: i64) {
        let Some(account) = self.shared.store.account(id) else {
            return;
        };
        let question = with(self.shared.texts().remove_question, &account.email);
        if self.window.confirm(&question) {
            self.jobs.remove(&id);
            self.refreshing.clear();
            self.show_refreshing();
            oauth::forget(&account.email);
            self.check(self.shared.store.remove_account(id));
            self.view = View::default();
            self.show_place();
            self.show_dialog(page::settings(&self.shared, ""));
        }
    }
}

fn prefixed(prefix: &str, subject: &str) -> String {
    let has_it = subject.get(..prefix.len()).is_some_and(|s| s.eq_ignore_ascii_case(prefix));
    if has_it { subject.into() } else { format!("{prefix} {subject}") }
}

fn read_files(shared: &Shared, draft: &Draft) -> Result<Vec<File>, String> {
    let read = |file: &DraftFile| match &file.source {
        Source::Path(path) => {
            send::read_file(&file.name, path).map_err(|e| format!("{}: {e}", file.name))
        }
        Source::Part(id, part) => {
            let raw = shared.store.raw(*id).ok_or_else(|| file.name.clone())?;
            message::attachment(&raw, *part).ok_or_else(|| file.name.clone())
        }
    };
    draft.files.iter().map(read).collect()
}

/// Sends the message, keeps a copy, and puts away the draft that it was.
fn deliver(shared: &Shared, draft: &Draft, sent: String, jobs: &Sender<Job>) -> Result<(), String> {
    let store = &shared.store;
    let account = store.account(draft.account).ok_or("no account")?;
    let message = send::build(draft, &account, read_files(shared, draft)?, false)?;
    send::send(&message, &account, &shared.password(&account)?)?;

    if account.keeps_what_is_sent() {
        if let Some(sent) = store.folder_with(account.id, Role::Sent) {
            let _ = jobs.send(Job::Sync(sent.id));
        }
    } else {
        let raw = message.formatted();
        let _ = jobs.send(Job::Append { folder: sent, raw, is_draft: false, replaces: None });
    }
    let find = |id: Option<i64>| {
        let m = store.message(id?).filter(|m| m.account == account.id)?;
        Some((store.folder(m.folder)?.path, vec![m.uid], m))
    };
    if let Some((folder, uids, _)) = find(draft.answers) {
        let _ = jobs.send(Job::Flag { folder, uids, flag: "\\Answered", on: true });
    }
    if let Some((folder, uids, m)) = find(draft.draft) {
        let _ = store.remove_messages(&[m]);
        let _ = jobs.send(Job::Delete { folder, uids });
    }
    Ok(())
}

/// Signs in to both servers, and only then keeps the account.
fn add_account(shared: &Shared, new: NewAccount) -> Result<i64, String> {
    let secret = if new.auth == Auth::Password {
        // Google shows its app passwords in groups, with spaces that are not part of them.
        let is_google = new.imap.host == "imap.gmail.com";
        if is_google { new.password.replace(' ', "") } else { new.password }
    } else {
        oauth::sign_in(&new.email, new.auth, &shared.config(), shared.texts())?
    };
    let account = Account {
        id: 0,
        user: if new.user.trim().is_empty() { new.email.clone() } else { new.user.trim().into() },
        email: new.email,
        name: new.name,
        auth: new.auth,
        secret: shell::encrypt(&secret).map_err(|e| e.to_string())?,
        imap: new.imap,
        smtp: new.smtp,
    };
    let password = shared.password(&account)?;
    sync::connect(&account, &password).map_err(|e| format!("IMAP: {e}"))?;
    let smtp = send::transport(&account, &password)?.test_connection();
    match smtp {
        Ok(true) => shared.store.save_account(&account).map_err(|e| e.to_string()),
        Ok(false) => Err(format!("SMTP: {}", account.smtp.host)),
        Err(e) => Err(format!("SMTP: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_from_the_page_are_understood() {
        let connect = r#"{"do":"connect","email":"a@x.com","auth":"password","password":"p",
            "imap":{"host":" imap.x.com ","port":"993","security":"tls"},
            "smtp":{"host":"smtp.x.com","port":587,"security":"starttls"}}"#;
        let Ok(Command::Connect(new)) = serde_json::from_str(connect) else {
            panic!("not understood");
        };
        assert_eq!((new.imap.host.as_str(), new.imap.port), ("imap.x.com", 993));
        assert_eq!((new.smtp.port, new.smtp.security), (587, Security::StartTls));
        for command in [
            Command::Go { account: None, place: Place::Role(Role::Inbox) },
            Command::Go { account: Some(1), place: Place::Folder(2) },
            Command::Send { draft: Draft::default() },
            Command::SaveSettings(NewSettings::default()),
            Command::More,
        ] {
            let text = serde_json::to_string(&command).unwrap();
            assert!(serde_json::from_str::<Command>(&text).is_ok(), "{text}");
        }
    }

    #[test]
    fn a_subject_gets_its_prefix_once() {
        assert_eq!(prefixed("Re:", "Olá"), "Re: Olá");
        assert_eq!(prefixed("Re:", "RE: Olá"), "RE: Olá");
        assert_eq!(prefixed("Fwd:", "é"), "Fwd: é");
    }
}
