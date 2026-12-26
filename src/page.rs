//! Everything the window shows, written as HTML. Each function is one region of the page.

use crate::account::{Account, Auth, Security, Server};
use crate::command::{Command, NewAccount};
use crate::config::Config;
use crate::i18n::{LANGUAGES, Language, with};
use crate::message::{self, Attachment};
use crate::send::Draft;
use crate::shared::Shared;
use crate::store::{Conversation, Folder, Label, Message, Order, Place, Role, Search, Store};
use crate::theme::{self, THEMES};
use crate::{View, date, oauth, shell, update};
use maud::{DOCTYPE, Html, html};
use std::collections::BTreeMap;

const SCRIPT: &str = include_str!("../assets/app.js");
const STYLE: &str = include_str!("../assets/style.css");
const MESSAGE_STYLE: &str = include_str!("../assets/message.css");
const ICONS: &str = include_str!("../assets/icons.svg");

/// Nothing from outside can run or load in the window. A message is shown in a frame with rules
/// of its own, which let it have images but no scripts.
const PAGE_RULES: &str = "default-src 'none'; script-src 'self'; style-src 'self'; \
    img-src 'self' data:; frame-src 'self'; base-uri 'none'; form-action 'none'";
const MESSAGE_RULES: &str = "sandbox allow-same-origin allow-modals; default-src 'none'; \
    style-src 'self' 'unsafe-inline'; form-action 'none'; base-uri 'none'";

/// It has no window to move, and no place for some of the settings.
const IS_PHONE: bool = cfg!(target_os = "android");

/// Elsewhere, the system decides.
const HAS_ACCELERATION_CHOICE: bool = cfg!(any(windows, target_os = "linux"));

/// Type, rules and contents of what the window asks for.
pub type Response = (String, String, Vec<u8>);

/// Answers the requests of the window, such as "/message/12".
pub fn respond(
    path: &str,
    query: &str,
    shared: &Shared,
    view: &View,
    is_maximized: bool,
) -> Option<Response> {
    let text = |kind: &str, rules: &str, text: String| {
        Some((format!("{kind}; charset=utf-8"), rules.into(), text.into_bytes()))
    };
    let mut parts = path.trim_matches('/').split('/');
    match (parts.next()?, parts.next(), parts.next()) {
        ("", ..) => text("text/html", PAGE_RULES, whole(shared, view, is_maximized).into_string()),
        ("app.js", ..) => text("text/javascript", PAGE_RULES, SCRIPT.into()),
        ("style.css", ..) => {
            text("text/css", PAGE_RULES, STYLE.to_string() + &theme::style(&shared.config()))
        }
        ("message.css", ..) => {
            let style = MESSAGE_STYLE.to_string() + &theme::message_style(&shared.config());
            text("text/css", PAGE_RULES, style)
        }
        ("background", ..) => {
            let name = shared.config().background;
            let picture = std::fs::read(shared.folder.join(&name)).ok()?;
            let kind = shell::content_type(name.rsplit('.').next()?);
            Some((kind, PAGE_RULES.into(), picture))
        }
        ("message", Some(id), _) => {
            let id = id.parse().ok()?;
            let show_images = query == "images";
            let from = if show_images { " https: http:" } else { "" };
            let rules = format!("{MESSAGE_RULES}; img-src 'self' data:{from}");
            text("text/html", &rules, message::page(&shared.store.raw(id)?, id, show_images))
        }
        ("part", Some(id), Some(part)) => {
            let raw = shared.store.raw(id.parse().ok()?)?;
            let (_, kind, contents) = message::attachment(&raw, part.parse().ok()?)?;
            let is_image = kind.starts_with("image/");
            is_image.then(|| (kind, "sandbox; default-src 'none'".into(), contents))
        }
        _ => None,
    }
}

fn whole(shared: &Shared, view: &View, is_maximized: bool) -> Html {
    let t = shared.texts();
    html! {
        (DOCTYPE)
        html lang=(t.code) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width";
                title { "Eskop" }
                link rel="icon" href="data:,";
                link rel="stylesheet" href="/style.css";
                script src="/app.js" defer {}
            }
            body data-maximized[is_maximized] data-phone[IS_PHONE] {
                (Html::from_already_escaped(ICONS.into()))
                div id="title-bar" {
                    div class="brand" { (icon("eskop")) "Eskop" }
                    (window_button("minimize", t.minimize, &Command::Minimize))
                    (window_button("maximize", t.maximize, &Command::Maximize))
                    (window_button("restore", t.restore, &Command::Restore))
                    (window_button("close", t.close, &Command::Close))
                }
                nav id="sidebar" { (sidebar(shared, view)) }
                header {
                    button type="button" class="round" id="places" title=(t.menu) aria-label=(t.menu) { (icon("menu")) }
                    div id="search-box" { (search_box(view, t)) }
                    (button("refresh", t.refresh, &Command::Refresh))
                    (button("settings", t.settings, &Command::Settings { section: "general".into() }))
                }
                main data-split[shared.config().reading_pane] {
                    section id="list" hidden[view.open.is_some()] { (list(shared, view)) }
                    section id="reader" hidden[view.open.is_none()] { (reader(shared, view)) }
                }
                aside id="composer" {}
                div id="dialog" {}
                // By itself, the browser would close it when the finger that opened it leaves the screen.
                div id="context" popover="manual" {}
                div id="tip" popover="manual" {}
                div id="toast" role="status" {}
                div id="top-edge" {}
            }
        }
    }
}

/// As in Windows, the Tab key does not stop at them.
fn window_button(name: &str, text: &str, command: &Command) -> Html {
    html! {
        button type="button" class={ "round " (name) } tabindex="-1" title=(text) aria-label=(text)
            data-command=(json(command)) { (icon(name)) }
    }
}

fn json(command: &Command) -> String {
    serde_json::to_string(command).unwrap_or_default()
}

/// The drawings are in `assets/icons.svg`.
fn icon(name: &str) -> Html {
    html! { svg class="icon" aria-hidden="true" { use href={ "#icon-" (name) } {} } }
}

fn button(drawing: &str, text: &str, command: &Command) -> Html {
    html! {
        button type="button" class="round" title=(text) aria-label=(text)
            data-command=(json(command)) { (icon(drawing)) }
    }
}

pub fn search_box(view: &View, t: &Language) -> Html {
    let s = &view.search;
    let has_filters = Search { text: String::new(), ..s.clone() } != Search::default();
    let mut places = vec![(String::new(), t.anywhere.to_string())];
    places.extend(Role::ALL.map(|r| (r.key().into(), role_name(r, t).into())));
    let clear = Command::Go { account: view.account, place: view.place };
    html! {
        form class="search" data-command=(json(&Command::Search(Search::default()))) {
            (icon("search"))
            input type="search" name="text" id="search" placeholder=(t.search)
                aria-label=(t.search) value=(s.text);
            details class="menu" {
                summary class="round" title=(t.filters) aria-label=(t.filters)
                    data-on[has_filters] { (icon("filter")) }
                div class="fields" {
                    (field("text", "from", t.from, &s.from))
                    (field("text", "to", t.to, &s.to))
                    (field("text", "subject", t.subject, &s.subject))
                    (select("role", t.search_in, &places, &s.role))
                    div class="pair" {
                        (field("date", "after", t.after, &s.after))
                        (field("date", "before", t.before, &s.before))
                    }
                    (toggle("attachments", t.with_files, s.attachments))
                    (toggle("unread", t.only_unread, s.unread))
                    (toggle("starred", t.starred, s.starred))
                    footer {
                        button type="button" data-command=(json(&clear)) { (t.clear) }
                        button type="submit" class="main" { (t.search_button) }
                    }
                }
            }
        }
    }
}

fn role_name(role: Role, t: &Language) -> &'static str {
    match role {
        Role::Inbox => t.inbox,
        Role::Sent => t.sent,
        Role::Drafts => t.drafts,
        Role::Archive => t.archive,
        Role::Spam => t.spam,
        Role::Trash => t.trash,
    }
}

pub fn sidebar(shared: &Shared, view: &View) -> Html {
    let t = shared.texts();
    let accounts = shared.store.accounts();
    let unread = shared.store.unread();
    let folders: Vec<Folder> = accounts.iter().flat_map(|a| shared.store.folders(a.id)).collect();
    let in_view = |f: &&Folder| view.account.is_none_or(|account| account == f.account);
    let unread_in = |role: Role| -> u32 {
        let folders = folders.iter().filter(in_view).filter(|f| f.role == Some(role));
        folders.filter_map(|f| unread.get(&f.id)).sum()
    };
    let place = |place: Place, drawing: &str, text: &str, count: u32| {
        let is_current = view.search.is_empty() && view.place == place;
        html! {
            button type="button" class="place" aria-current=[is_current.then_some("page")]
                data-command=(json(&Command::Go { account: view.account, place })) {
                (icon(drawing))
                span { (text) }
                @if count > 0 { b { (count) } }
            }
        }
    };
    html! {
        button type="button" class="write" data-command=(json(&Command::Write)) {
            (icon("pencil")) (t.write)
        }
        (place(Place::Role(Role::Inbox), "inbox", t.inbox, unread_in(Role::Inbox)))
        (place(Place::Starred, "star", t.starred, 0))
        (place(Place::Role(Role::Sent), "send", t.sent, 0))
        (place(Place::Role(Role::Drafts), "file", t.drafts, 0))
        (place(Place::Role(Role::Archive), "archive", t.archive, 0))
        (place(Place::Role(Role::Spam), "alert", t.spam, unread_in(Role::Spam)))
        (place(Place::Role(Role::Trash), "trash", t.trash, 0))
        @if view.account.is_some() || accounts.len() == 1 {
            @for f in folders.iter().filter(in_view).filter(|f| f.role.is_none()) {
                (place(Place::Folder(f.id), "folder", &f.name, unread.get(&f.id).copied().unwrap_or(0)))
            }
        }
        h2 { (t.labels) }
        @for l in shared.store.labels() {
            @let is_current = view.search.is_empty() && view.place == Place::Label(l.id);
            button type="button" class="place" aria-current=[is_current.then_some("page")]
                data-command=(json(&Command::Go { account: view.account, place: Place::Label(l.id) })) {
                span class={ "dot c" (l.color) } {}
                span { (l.name) }
            }
        }
        button type="button" class="place"
            data-command=(json(&Command::EditLabel { id: None, ids: vec![] })) {
            (icon("plus")) span { (t.new_label) }
        }
        h2 { (t.accounts) }
        @if accounts.len() > 1 {
            (account_button(None, t.all_accounts, GRAY, None, view, t))
        }
        @for a in &accounts {
            @let color = color(&shared.store, &a.email);
            (account_button(Some(a.id), &a.email, color, view.errors.get(&a.id), view, t))
        }
        button type="button" class="place" data-command=(json(&Command::AddAccount)) {
            (icon("plus")) span { (t.add_account) }
        }
    }
}

fn account_button(
    account: Option<i64>,
    text: &str,
    color: u32,
    error: Option<&String>,
    view: &View,
    t: &Language,
) -> Html {
    let command = Command::Go { account, place: Place::Role(Role::Inbox) };
    let title = error.map_or(text.to_string(), |e| format!("{}\n{e}", with(t.offline, text)));
    html! {
        button type="button" class="place" title=(title) data-command=(json(&command))
            aria-current=[(view.account == account).then_some("true")] {
            span class={ "dot c" (color) } {}
            span { (text) }
            @if error.is_some() { (icon("alert")) }
        }
    }
}

/// The colors are in `style.css`.
const COLORS: u32 = 12;
const GRAY: u32 = 7;

/// The color chosen for an address. Without one, the same person always gets the same color.
fn color(store: &Store, email: &str) -> u32 {
    let of_text = || email.bytes().fold(0u32, |sum, b| sum.wrapping_mul(31).wrapping_add(b as u32));
    store.color(email).unwrap_or_else(|| of_text() % COLORS)
}

/// The colors to choose from.
fn colors(chosen: u32, t: &Language) -> Html {
    html! {
        div class="colors" role="radiogroup" aria-label=(t.color) {
            @for color in 0..COLORS {
                input type="radio" name="color" value=(color) class={ "c" (color) }
                    checked[color == chosen];
            }
        }
    }
}

pub fn list(shared: &Shared, view: &View) -> Html {
    let t = shared.texts();
    let store = &shared.store;
    let accounts = store.accounts();
    let shows_account = view.account.is_none() && accounts.len() > 1;
    if accounts.is_empty() {
        return html! {
            div class="empty" {
                (icon("eskop"))
                p { (t.welcome) }
                button type="button" class="main" data-command=(json(&Command::AddAccount)) {
                    (t.add_account)
                }
            }
        };
    }
    let c = shared.config();
    let conversations = store.conversations(&view.query(&c));
    let has_more =
        conversations.len() as u32 == view.limit || !view.folders_to_complete(store).is_empty();
    // Messages of several accounts have no folder in common to go to.
    let folders = match (view.account, accounts.as_slice()) {
        (Some(account), _) => store.folders(account),
        (None, [only]) => store.folders(only.id),
        _ => Vec::new(),
    };
    html! {
        div class="tools" {
            input type="checkbox" id="select-all" title=(t.select_all) aria-label=(t.select_all);
            span class="place-name" { (place_name(shared, view)) }
            div class="actions" { (actions(vec![], view.role(store), true, &folders, &[], shared)) }
            div class="end" {
                @if let (Place::Label(id), true) = (view.place, view.search.is_empty()) {
                    (button("pencil", t.edit_label, &Command::EditLabel { id: Some(id), ids: vec![] }))
                }
                (button("settings", t.view_options, &Command::Settings { section: "list".into() }))
            }
        }
        ul class="rows" {
            @for line in &conversations { (row(line, shows_account, view.open, &c, shared)) }
        }
        @if conversations.is_empty() { p class="empty" { (icon("inbox")) (t.nothing_here) } }
        @if has_more {
            button type="button" class="more" data-command=(json(&Command::More)) { (t.older) }
        }
    }
}

fn place_name(shared: &Shared, view: &View) -> String {
    let t = shared.texts();
    match view.place {
        _ if !view.search.text.is_empty() => with(t.results_for, &view.search.text),
        _ if !view.search.is_empty() => t.filtered.into(),
        Place::Label(id) => {
            let labels = shared.store.labels().into_iter();
            labels.filter(|l| l.id == id).map(|l| l.name).collect()
        }
        Place::Role(role) => role_name(role, t).into(),
        Place::Starred => t.starred.into(),
        Place::Folder(id) => shared.store.folder(id).map(|f| f.name).unwrap_or_default(),
    }
}

/// What can be done with messages, which have the labels `has`. Without ids, the page uses those
/// that are selected.
fn actions(
    ids: Vec<i64>,
    role: Option<Role>,
    seen: bool,
    folders: &[Folder],
    has: &[Label],
    shared: &Shared,
) -> Html {
    let t = shared.texts();
    let is_for_selected = ids.is_empty();
    let action = |drawing: &str, text: &str, command: Command| {
        html! {
            button type="button" class="round" title=(text) aria-label=(text)
                data-selected[is_for_selected] data-command=(json(&command)) { (icon(drawing)) }
        }
    };
    let is_spam = role == Some(Role::Spam);
    html! {
        @if !matches!(role, Some(Role::Archive | Role::Drafts)) {
            (action("archive", t.to_archive, Command::Archive { ids: ids.clone() }))
        }
        (action("trash", t.delete, Command::Delete { ids: ids.clone() }))
        @if is_spam {
            (action("inbox", t.not_spam, Command::NotSpam { ids: ids.clone() }))
        } @else if !matches!(role, Some(Role::Sent | Role::Drafts)) {
            (action("alert", t.report_spam, Command::Spam { ids: ids.clone() }))
        }
        @if is_for_selected || !seen {
            (action("mail-open", t.mark_read, Command::Read { ids: ids.clone(), seen: true }))
        }
        @if is_for_selected || seen {
            (action("mail", t.mark_unread, Command::Read { ids: ids.clone(), seen: false }))
        }
        details class="menu" {
            summary class="round" title=(t.label_as) aria-label=(t.label_as) { (icon("tag")) }
            div { (label_items(&ids, has, shared)) }
        }
        @if folders.len() > 1 {
            details class="menu" {
                summary class="round" title=(t.move_to) aria-label=(t.move_to) { (icon("folder")) }
                div {
                    @for f in folders.iter().filter(|f| f.role.is_none_or(|r| Some(r) != role)) {
                        button type="button" data-selected[is_for_selected]
                            data-command=(json(&Command::MoveTo { ids: ids.clone(), folder: f.id })) {
                            (f.role.map_or(f.name.as_str(), |r| role_name(r, t)))
                        }
                    }
                }
            }
        }
    }
}

fn label_items(ids: &[i64], has: &[Label], shared: &Shared) -> Html {
    let t = shared.texts();
    let is_for_selected = ids.is_empty();
    let item = |command: &Command, content: Html| {
        html! {
            button type="button" data-selected[is_for_selected] data-command=(json(command)) { (content) }
        }
    };
    html! {
        @for l in shared.store.labels() {
            (item(&Command::Label { ids: ids.into(), label: l.id }, html! {
                span class={ "dot c" (l.color) } {} (l.name) @if has.contains(&l) { " ✓" }
            }))
        }
        (item(&Command::EditLabel { id: None, ids: ids.into() }, html! { (icon("plus")) (t.new_label) }))
    }
}

/// Everything that can be done with one message, or with the conversation of a line of the list.
pub fn menu(m: &Message, is_in_reader: bool, shared: &Shared) -> Html {
    let t = shared.texts();
    let store = &shared.store;
    let (id, ids) = (m.id, vec![m.id]);
    let role = store.folder(m.folder).and_then(|f| f.role);
    let item = |drawing: &str, text: &str, command: Command| {
        html! { button type="button" data-command=(json(&command)) { (icon(drawing)) (text) } }
    };
    let from_sender = Search { from: m.from_email.clone(), ..Search::default() };
    html! {
        (item("reply", t.reply, Command::Reply { id, all: false }))
        (item("reply-all", t.reply_all, Command::Reply { id, all: true }))
        (item("forward", t.forward, Command::Forward { id }))
        hr;
        @if is_in_reader {
            (item("mail", t.mark_unread, Command::Read { ids, seen: false }))
            (item("trash", t.delete_one, Command::DeleteOne { id }))
            @if !IS_PHONE { button type="button" data-print=(id) { (icon("print")) (t.print) } }
        } @else {
            (item("archive", t.to_archive, Command::Archive { ids: ids.clone() }))
            (item("trash", t.delete, Command::Delete { ids: ids.clone() }))
            @if role == Some(Role::Spam) {
                (item("inbox", t.not_spam, Command::NotSpam { ids: ids.clone() }))
            } @else {
                (item("alert", t.report_spam, Command::Spam { ids: ids.clone() }))
            }
            @if m.seen {
                (item("mail", t.mark_unread, Command::Read { ids: ids.clone(), seen: false }))
            } @else {
                (item("mail-open", t.mark_read, Command::Read { ids: ids.clone(), seen: true }))
            }
            @let star = if m.flagged { t.remove_star } else { t.add_star };
            (item("star", star, Command::Star { ids: ids.clone(), on: !m.flagged }))
            hr;
            (label_items(&ids, &store.labels_of(m), shared))
        }
        hr;
        (item("search", t.from_sender, Command::Search(from_sender)))
        (item("download", t.save_message, Command::SaveMessage { id }))
        (item("file", t.view_original, Command::ViewOriginal { id }))
    }
}

pub fn original(raw: &[u8], t: &Language) -> Html {
    // A window cannot show the letters that stand for large files.
    let text = String::from_utf8_lossy(&raw[..raw.len().min(200_000)]);
    dialog(t.view_original, t, html! { pre { (text) } })
}

fn row(
    line: &Conversation,
    shows_account: bool,
    open: Option<i64>,
    c: &Config,
    shared: &Shared,
) -> Html {
    let t = shared.texts();
    let store = &shared.store;
    let m = &line.latest;
    let role = store.folder(m.folder).and_then(|f| f.role);
    let is_mine = matches!(role, Some(Role::Sent | Role::Drafts));
    let person = if is_mine { with(t.to_people, &m.recipients) } else { sender(m).to_string() };
    let command = if role == Some(Role::Drafts) {
        Command::EditDraft { id: m.id }
    } else {
        Command::Open { id: m.id }
    };
    let account_color = || store.account(m.account).map_or(GRAY, |a| color(store, &a.email));
    let ids = vec![m.id];
    html! {
        li class="row" data-unread[!m.seen] data-open[open == Some(m.id)] data-id=(m.id)
            data-command=(json(&command)) tabindex="0" {
            input type="checkbox" value=(m.id) aria-label=(m.subject);
            (star(m, t))
            @if c.avatars { (avatar(m, store)) }
            span class="person" {
                @if shows_account { span class={ "dot c" (account_color()) } {} }
                span { (person) }
                @if line.count > 1 { small { (line.count) } }
            }
            span class="text" {
                @for l in store.labels_of(m) { span class={ "label c" (l.color) } { (l.name) } }
                b { (subject(m, t)) }
                @if c.list_preview { " " span { (m.preview) } }
            }
            @if m.attachments { (icon("clip")) }
            time { (date::short(m.date, t)) }
            span class="quick" {
                @if role != Some(Role::Archive) {
                    (button("archive", t.to_archive, &Command::Archive { ids: ids.clone() }))
                }
                (button("trash", t.delete, &Command::Delete { ids: ids.clone() }))
                @if m.seen {
                    (button("mail", t.mark_unread, &Command::Read { ids, seen: false }))
                } @else {
                    (button("mail-open", t.mark_read, &Command::Read { ids, seen: true }))
                }
                (button("more", t.more, &Command::Menu { id: m.id, is_in_reader: false }))
            }
        }
    }
}

fn avatar(m: &Message, store: &Store) -> Html {
    let initial = sender(m).chars().find(|c| c.is_alphanumeric()).unwrap_or('?');
    html! { span class={ "avatar c" (color(store, &m.from_email)) } { (initial.to_uppercase()) } }
}

pub fn star(m: &Message, t: &Language) -> Html {
    let text = if m.flagged { t.remove_star } else { t.add_star };
    let command = Command::Star { ids: vec![m.id], on: !m.flagged };
    html! {
        button type="button" class="star" aria-pressed=(m.flagged) title=(text) aria-label=(text)
            data-command=(json(&command)) { (icon("star")) }
    }
}

fn sender(m: &Message) -> &str {
    if m.from_name.is_empty() { &m.from_email } else { &m.from_name }
}

fn subject<'a>(m: &'a Message, t: &'a Language) -> &'a str {
    if m.subject.is_empty() { t.no_subject } else { &m.subject }
}

pub fn reader(shared: &Shared, view: &View) -> Html {
    let t = shared.texts();
    let store = &shared.store;
    let Some(open) = view.open.and_then(|id| store.message(id)) else {
        return html! {};
    };
    let role = store.folder(open.folder).and_then(|f| f.role);
    let messages = shared.opened_with(&open);
    let labels = store.labels_of(&open);
    let last = messages.last().map_or(0, |m| m.id);
    let folders = store.folders(open.account);
    let show_images = shared.config().remote_images;
    html! {
        div class="tools" {
            (button("back", t.back, &Command::Back))
            div class="actions" { (actions(vec![open.id], role, true, &folders, &labels, shared)) }
        }
        h1 {
            (subject(&open, t))
            @for l in &labels { " " span class={ "label c" (l.color) } { (l.name) } }
        }
        @for m in &messages {
            (one_message(m, m.id == last || !m.seen, show_images, shared, t))
        }
        div class="answers" {
            button type="button" data-command=(json(&Command::Reply { id: last, all: false })) {
                (icon("reply")) (t.reply)
            }
            button type="button" data-command=(json(&Command::Reply { id: last, all: true })) {
                (icon("reply-all")) (t.reply_all)
            }
            button type="button" data-command=(json(&Command::Forward { id: last })) {
                (icon("forward")) (t.forward)
            }
        }
    }
}

fn one_message(
    m: &Message,
    is_open: bool,
    show_images: bool,
    shared: &Shared,
    t: &Language,
) -> Html {
    let raw = shared.store.raw(m.id);
    let files = raw.as_deref().map(message::attachments).unwrap_or_default();
    let hides_images = !show_images && raw.as_deref().is_some_and(message::has_remote_images);
    html! {
        details class="message" open[is_open] {
            summary {
                (avatar(m, &shared.store))
                span class="person" {
                    b { (sender(m)) } " " small { "<" (m.from_email) ">" }
                    small class="to" { (with(t.to_people, &m.recipients)) }
                }
                span class="preview" { (m.preview) }
                time { (date::long(m.date, t)) }
                span id={ "star-" (m.id) } { (star(m, t)) }
                span class="when-open" {
                    (button("reply", t.reply, &Command::Reply { id: m.id, all: false }))
                    (button("more", t.more, &Command::Menu { id: m.id, is_in_reader: true }))
                }
            }
            @if hides_images {
                p class="notice" {
                    (t.images_hidden) " "
                    button type="button" class="link" data-images { (t.show_images) } " · "
                    button type="button" class="link"
                        data-command=(json(&Command::AlwaysShowImages)) { (t.always_show) }
                }
            }
            @if raw.is_some() {
                iframe sandbox="allow-same-origin allow-modals" loading="lazy" title=(subject(m, t))
                    src={ "/message/" (m.id) (if show_images { "?images" } else { "" }) } {}
            } @else {
                p class="notice" { (t.loading) }
            }
            @if !files.is_empty() {
                ul class="files" { @for f in &files { (file(m.id, f, t)) } }
            }
        }
    }
}

fn file(id: i64, f: &Attachment, t: &Language) -> Html {
    let command = Command::SaveFile { id, part: f.part };
    html! {
        li {
            button type="button" title=(with(t.save_file, &f.name)) data-command=(json(&command)) {
                (icon("clip")) span { (f.name) } small { (size(f.size)) } (icon("download"))
            }
        }
    }
}

fn size(bytes: usize) -> String {
    match bytes {
        0..1024 => format!("{bytes} B"),
        1024..1_048_576 => format!("{} KB", bytes / 1024),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}

pub fn composer(draft: &Draft, shared: &Shared) -> Html {
    let t = shared.texts();
    let line = |name: &str, text: &str, value: &str| {
        html! {
            label { span { (text) } input name=(name) value=(value) autocomplete="off" spellcheck="false"; }
        }
    };
    let format = |command: &str, drawing: &str, text: &str| {
        html! {
            button type="button" class="round" title=(text) aria-label=(text)
                data-format=(command) { (icon(drawing)) }
        }
    };
    html! {
        form data-draft=(serde_json::to_string(draft).unwrap_or_default()) {
            header {
                span { (t.new_message) }
                button type="button" class="round" title=(t.save_and_close) aria-label=(t.save_and_close)
                    data-close { (icon("close")) }
            }
            label {
                span { (t.from) }
                select name="account" {
                    @for a in shared.store.accounts() {
                        option value=(a.id) selected[a.id == draft.account] {
                            (message::person(&a.name, &a.email))
                        }
                    }
                }
            }
            (line("to", t.to, &draft.to))
            (line("cc", t.cc, &draft.cc))
            (line("bcc", t.bcc, &draft.bcc))
            div id="suggestions" {}
            label {
                span { (t.subject) }
                input name="subject" value=(draft.subject) autocomplete="off";
            }
            div id="editor" contenteditable="true" role="textbox" aria-multiline="true"
                aria-label=(t.new_message) { (Html::from_already_escaped(draft.html.clone())) }
            ul class="files" id="files" {}
            footer {
                button type="submit" class="main" title="Ctrl+Enter" { (t.send) }
                (button("clip", t.attach, &Command::AddFiles))
                (format("bold", "bold", t.bold))
                (format("italic", "italic", t.italic))
                (format("underline", "underline", t.underline))
                (format("insertUnorderedList", "list", t.bullets))
                button type="button" class="round end" title=(t.discard) aria-label=(t.discard)
                    data-command=(json(&Command::Discard { draft: draft.draft })) { (icon("trash")) }
            }
        }
    }
}

pub fn suggestions(people: &[(String, String)]) -> Html {
    html! {
        @for (name, email) in people {
            button type="button" data-person=(message::person(name, email)) {
                (name) " " small { (email) }
            }
        }
    }
}

fn dialog(title: &str, t: &Language, content: Html) -> Html {
    html! {
        div class="box" role="dialog" aria-modal="true" aria-label=(title) {
            header {
                h1 { (title) }
                button type="button" class="round" title=(t.close) aria-label=(t.close)
                    data-close-dialog { (icon("close")) }
            }
            (content)
        }
    }
}

fn field(kind: &str, name: &str, text: &str, value: &str) -> Html {
    html! {
        label { span { (text) } input type=(kind) name=(name) value=(value) spellcheck="false"; }
    }
}

/// `options` are what is saved and what is shown.
fn select(name: &str, text: &str, options: &[(String, String)], chosen: &str) -> Html {
    html! {
        label {
            span { (text) }
            select name=(name) {
                @for (value, shown) in options {
                    option value=(value) selected[value == chosen] { (shown) }
                }
            }
        }
    }
}

fn options(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(value, text)| (value.to_string(), text.to_string())).collect()
}

fn toggle(name: &str, text: &str, on: bool) -> Html {
    html! { label class="toggle" { input type="checkbox" name=(name) checked[on]; span { (text) } } }
}

/// Each choice is saved as soon as it is made. `section` is the one that starts open.
pub fn settings(shared: &Shared, section: &str) -> Html {
    let (t, c) = (shared.texts(), shared.config());
    let mut languages = options(&[("auto", t.language_auto)]);
    languages.extend(LANGUAGES.iter().map(|l| (l.code.into(), l.name.into())));
    let orders = Order::ALL.map(Order::key).into_iter().zip(t.orders).collect::<Vec<_>>();
    let part = |name: &str, text: &str, content: Html| {
        html! {
            details name="section" open[name == section] { summary { (text) } (content) }
        }
    };
    let content = html! {
        form data-auto data-command=(json(&Command::SaveSettings(Default::default()))) {
            (part("general", t.general, html! {
                (select("language", t.language, &languages, &c.language))
                (toggle("notifications", t.notifications, c.notifications))
                @if IS_PHONE {
                    label class="toggle" {
                        input type="checkbox" name="keep_connected" checked[c.keep_connected];
                        span { (t.keep_connected) br; small { (t.keep_connected_hint) } }
                    }
                }
                (toggle("remote_images", t.always_show_images, c.remote_images))
                (toggle("auto_update", if update::CAN_INSTALL { t.auto_update } else { t.tell_updates }, c.auto_update))
                @if !IS_PHONE {
                    (toggle("start_with_computer", t.start_with_computer, shell::starts_with_computer()))
                }
                @if HAS_ACCELERATION_CHOICE {
                    (toggle("hardware_acceleration", t.hardware_acceleration, c.hardware_acceleration))
                }
                label { span { (t.signature) } textarea name="signature" rows="3" { (c.signature) } }
            }))
            (part("appearance", t.appearance, appearance(&c, t)))
            (part("list", t.list_and_messages, html! {
                (select("order", t.order, &options(&orders), c.order.key()))
                (toggle("conversations", t.group_conversations, c.conversations))
                (toggle("list_preview", t.show_preview, c.list_preview))
                (toggle("avatars", t.show_avatars, c.avatars))
                (toggle("reading_pane", t.reading_pane, c.reading_pane))
            }))
            (part("registration", t.registration, html! {
                p { (t.registration_hint) }
                (field("text", "google_client_id", "Google: client ID", &c.google_client_id))
                (field("password", "google_client_secret", "Google: client secret", &c.google_client_secret))
                (field("text", "microsoft_client_id", "Microsoft: client ID", &c.microsoft_client_id))
            }))
        }
        h2 { (t.accounts) }
        ul class="accounts" {
            @for a in shared.store.accounts() {
                li {
                    span class={ "dot c" (color(&shared.store, &a.email)) } {}
                    span { (a.email) }
                    button type="button" class="link"
                        data-command=(json(&Command::EditAccount { id: a.id })) { (t.edit) }
                    button type="button" class="link"
                        data-command=(json(&Command::RemoveAccount { id: a.id })) { (t.remove) }
                }
            }
        }
        button type="button" data-command=(json(&Command::AddAccount)) { (t.add_account) }
        div class="version" {
            span { "Eskop " (update::VERSION) }
            button type="button" class="link" data-command=(json(&Command::CheckUpdates)) { (t.check_updates) }
        }
    };
    dialog(t.settings, t, content)
}

pub fn new_version(version: &str, t: &Language) -> Html {
    let download = Command::OpenLink { url: update::DOWNLOAD_PAGE.into() };
    let content = html! {
        p { (with(t.new_version, version)) }
        p { (t.how_to_update) }
        footer {
            button type="button" class="main" data-command=(json(&download)) { (t.download) }
        }
    };
    dialog(t.check_updates, t, content)
}

fn appearance(c: &Config, t: &Language) -> Html {
    let numbers = |values: &[u32], unit: &str| -> Vec<(String, String)> {
        values.iter().map(|n| (n.to_string(), format!("{n}{unit}"))).collect()
    };
    let mut themes = vec![("auto", t.language_auto)];
    themes.extend(THEMES.iter().map(|theme| theme.name).zip(t.themes));
    themes.push((theme::CUSTOM, t.custom));
    let mut fonts = options(&[("", t.theme_font)]);
    fonts.extend(shell::fonts().into_iter().map(|font| (font.clone(), font)));
    let text_sizes = numbers(&[12, 13, 14, 15, 16, 18, 20, 22, 24], " px");
    let zooms = numbers(&[75, 80, 90, 100, 110, 125, 150, 175], "%");
    let rows = ["34", "42", "56"].into_iter().zip(t.item_sizes).collect::<Vec<_>>();
    let color_names = ["color_background", "color_surface", "color_text", "color_accent"];
    let colors = color_names.into_iter().zip(t.custom_colors).zip(c.colors);
    html! {
        (select("theme", t.theme, &options(&themes), &c.theme))
        div class="custom" {
            @for ((name, text), color) in colors {
                (field("color", name, text, &format!("#{color:06x}")))
            }
        }
        div class="pair" {
            (select("font", t.font, &fonts, &c.font))
            (select("font_size", t.font_size, &text_sizes, &c.font_size.to_string()))
            (select("zoom", t.interface_size, &zooms, &c.zoom.to_string()))
            (select("row_height", t.item_size, &options(&rows), &c.row_height.to_string()))
        }
        div class="picture" {
            span { (t.background_image) }
            button type="button" data-command=(json(&Command::PickBackground)) { (t.choose_image) }
            @if !c.background.is_empty() {
                button type="button" data-command=(json(&Command::RemoveBackground)) { (t.remove) }
            }
        }
        label class="slider" hidden[c.background.is_empty()] {
            span { (t.opacity) }
            input type="range" name="opacity" min="20" max="100" step="5" value=(c.opacity);
        }
    }
}

/// `ids` are the messages that get a new label as soon as it exists.
pub fn edit_label(label: Option<&Label>, ids: Vec<i64>, shared: &Shared) -> Html {
    let t = shared.texts();
    let id = label.map(|l| l.id);
    let command = Command::SaveLabel { id, ids, name: String::new(), color: 0 };
    // A new one gets a color that was not used yet.
    let color = label.map_or(shared.store.labels().len() as u32 % COLORS, |l| l.color);
    let content = html! {
        form data-command=(json(&command)) {
            (field("text", "name", t.label_name, label.map_or("", |l| &l.name)))
            (colors(color, t))
            footer {
                @if let Some(id) = id {
                    button type="button" data-command=(json(&Command::RemoveLabel { id })) { (t.remove) }
                }
                button type="submit" class="main" { (t.save) }
            }
        }
    };
    dialog(if label.is_some() { t.edit_label } else { t.new_label }, t, content)
}

pub fn edit_account(a: &Account, shared: &Shared) -> Html {
    let t = shared.texts();
    let command = Command::SaveAccount { id: a.id, name: String::new(), color: 0 };
    let content = html! {
        form data-command=(json(&command)) {
            p { b { (a.email) } }
            (field("text", "name", t.your_name, &a.name))
            (colors(color(&shared.store, &a.email), t))
            footer {
                button type="button" data-command=(json(&Command::SignInAgain { id: a.id })) {
                    (match a.auth {
                        Auth::Password => t.change_password.into(),
                        Auth::Google => with(t.sign_in_with, "Google"),
                        Auth::Microsoft => with(t.sign_in_with, "Microsoft"),
                    })
                }
                button type="submit" class="main" { (t.save) }
            }
        }
    };
    dialog(t.edit_account, t, content)
}

/// The most used addresses need only what comes before the "@".
pub fn ask_address(t: &Language) -> Html {
    let command = Command::FindServers {
        user: String::new(),
        domain: String::new(),
        own_domain: String::new(),
        name: String::new(),
    };
    let content = html! {
        form data-command=(json(&command)) {
            p { (t.add_account_hint) }
            div class="address" {
                (field("text", "user", t.email, ""))
                select name="domain" aria-label=(t.domain) {
                    @for domain in ["gmail.com", "hotmail.com", "outlook.com"] {
                        option value=(domain) { "@" (domain) }
                    }
                    option value="" { "@" (t.domain_example) }
                }
            }
            div class="own-domain" {
                label {
                    span { (t.domain) }
                    input type="text" name="own_domain" placeholder=(t.domain_example) spellcheck="false";
                }
                p { (t.own_domain_hint) }
            }
            (field("text", "name", t.your_name, ""))
            footer { button type="submit" class="main" { (t.go_on) } }
        }
    };
    dialog(t.add_account, t, content)
}

pub fn wait(title: &str, text: &str, t: &Language) -> Html {
    dialog(title, t, html! { p class="wait" { (text) } })
}

const APP_PASSWORDS: &str = "myaccount.google.com/apppasswords";

/// The last step of adding an account, with what was found about its address. Also changes the
/// password of one that is already here.
pub fn sign_in(
    title: &str,
    new: &NewAccount,
    provider: Option<Auth>,
    error: &str,
    config: &Config,
    t: &Language,
) -> Html {
    let name = if provider == Some(Auth::Microsoft) { "Microsoft" } else { "Google" };
    let is_ready = provider.is_some_and(|p| oauth::is_ready(p, config));
    let has_password = provider != Some(Auth::Microsoft);
    let content = html! {
        form data-command=(json(&Command::Connect(new.clone()))) {
            p { b { (new.email) } }
            @if !error.is_empty() { p class="error" { (error) } }
            @if let Some(provider) = provider && is_ready {
                button type="submit" class="main" name="auth" value=(provider.key()) formnovalidate {
                    (with(t.sign_in_with, name))
                }
            }
            @if !has_password && !is_ready { p { (with(t.needs_registration, name)) } }
            @if has_password {
                @if provider == Some(Auth::Google) {
                    p {
                        (t.app_password_hint) " " (link(APP_PASSWORDS)) " "
                        button type="button" popovertarget="help" { (t.help) }
                    }
                    (app_password_help(t))
                }
                (field("password", "password", t.password, ""))
                // With an own domain, what was found may need a correction.
                details open[provider.is_none()] {
                    summary { (t.servers) }
                    (field("text", "user", t.user, &new.user))
                    (server("imap", t.receiving, &new.imap, t))
                    (server("smtp", t.sending, &new.smtp, t))
                }
                footer {
                    button type="submit" class=(if is_ready { "" } else { "main" }) name="auth"
                        value="password" { (t.connect) }
                }
            }
        }
    };
    dialog(title, t, content)
}

fn link(address: &str) -> Html {
    let command = Command::OpenLink { url: format!("https://{address}") };
    html! { button type="button" class="link" data-command=(json(&command)) { (address) } }
}

/// For who has never heard of an app password.
fn app_password_help(t: &Language) -> Html {
    let two_steps = "myaccount.google.com/signinoptions/twosv";
    let pages = [Some(two_steps), None, Some(APP_PASSWORDS), None, None, None];
    html! {
        div id="help" popover {
            h1 { (t.app_password_title) }
            p { (t.app_password_about) }
            ol {
                @for (step, page) in t.app_password_steps.iter().zip(pages) {
                    li { (step) @if let Some(page) = page { br; (link(page)) } }
                }
            }
            h2 { (t.app_password_problems_title) }
            ul { @for problem in t.app_password_problems { li { (problem) } } }
            footer {
                button type="button" class="main" popovertarget="help" { (t.close) }
            }
        }
    }
}

fn server(name: &str, text: &str, s: &Server, t: &Language) -> Html {
    let security = |s: Security| match s {
        Security::Tls => "TLS",
        Security::StartTls => "STARTTLS",
        Security::None => t.no_security,
    };
    html! {
        fieldset {
            legend { (text) }
            input name={ (name) ".host" } value=(s.host) aria-label=(t.server) placeholder=(t.server);
            input type="number" name={ (name) ".port" } value=(s.port) min="1" max="65535"
                aria-label=(t.port);
            select name={ (name) ".security" } aria-label=(t.security) {
                @for option in Security::ALL {
                    option value=(option.key()) selected[option == s.security] { (security(option)) }
                }
            }
        }
    }
}

/// Errors of the accounts, by id.
pub type Errors = BTreeMap<i64, String>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::{add, list, sample};
    use std::path::PathBuf;

    #[test]
    fn nothing_from_a_message_becomes_part_of_the_page() {
        let (store, account) = sample();
        let inbox = store.folder_with(account, Role::Inbox).unwrap().id;
        add(&store, inbox, 1, "a@x", "", "<script>alert(1)</script>\"'");
        let shared = Shared::new(store, Config::default(), PathBuf::new(), Box::new(|| ()), None);
        let mut view = View::default();
        view.open = Some(list(&shared.store, &view.search)[0].latest.id);
        let page = whole(&shared, &view, false).into_string();
        assert_eq!(page.matches("<script").count(), 1);
        assert!(page.matches("&lt;script&gt;").count() >= 2);
    }

    #[test]
    fn only_images_are_given_to_the_window() {
        let (store, account) = sample();
        let inbox = store.folder_with(account, Role::Inbox).unwrap().id;
        add(&store, inbox, 1, "a@x", "", "Hi");
        let shared = Shared::new(store, Config::default(), PathBuf::new(), Box::new(|| ()), None);
        let respond = |path: &str| respond(path, "", &shared, &View::default(), false);
        assert!(respond("/message/1").unwrap().1.contains("sandbox"));
        assert!(respond("/part/1/0").is_none());
        assert!(respond("/message/2").is_none() && respond("/other").is_none());
    }
}
