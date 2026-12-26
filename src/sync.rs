//! Keeps the store in line with the mail servers, through IMAP.
//!
//! Each account has two threads: one waits for news, the other carries out what the person does.

use crate::account::{Account, Auth, Security};
use crate::message::{self, Summary};
use crate::shared::{Event, Shared};
use crate::store::{Folder, Role};
use base64::Engine;
use base64::alphabet::IMAP_MUTF7;
use base64::engine::general_purpose::{GeneralPurpose, NO_PAD};
use imap::extensions::idle::{SetReadTimeout, stop_on_any};
use imap::types::{Fetch, Flag, Name};
use imap::{Authenticator, Client};
use std::collections::{BTreeMap, HashSet};
use std::fmt::{Display, Formatter};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// How many messages of a folder are downloaded at first, and each time older ones are asked for.
const PAGE: u32 = 200;
const BATCH: usize = 20;
/// Bigger messages are downloaded only when opened. Until then, their beginning is enough.
const SMALL: u32 = 256 * 1024;
const BEGINNING: u32 = 32 * 1024;

const CHECK_ALL_EVERY: Duration = Duration::from_secs(5 * 60);
/// For the few servers that do not tell when a message arrives.
const CHECK_INBOX_EVERY: Duration = Duration::from_secs(60);
const TIMEOUT: Duration = Duration::from_secs(60);
const RETRY_AFTER: Duration = Duration::from_secs(10);
const RETRY_AFTER_AT_MOST: Duration = Duration::from_secs(5 * 60);

type Session = imap::Session<Stream>;

/// Something to do on the server.
pub enum Job {
    Sync(i64),
    Older(i64),
    Download(i64),
    Flag {
        folder: String,
        uids: Vec<u32>,
        flag: &'static str,
        on: bool,
    },
    Move {
        folder: String,
        uids: Vec<u32>,
        to: String,
    },
    Delete {
        folder: String,
        uids: Vec<u32>,
    },
    /// Puts a message in a folder. A draft takes the place of `replaces`.
    Append {
        folder: String,
        raw: Vec<u8>,
        is_draft: bool,
        replaces: Option<u32>,
    },
}

#[derive(Debug)]
pub enum Error {
    /// The connection failed, so it is worth trying again on a new one.
    Connection(String),
    Refused(String),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            Error::Connection(e) | Error::Refused(e) => f.write_str(e),
        }
    }
}

impl From<imap::Error> for Error {
    fn from(e: imap::Error) -> Self {
        match e {
            imap::Error::No(_) | imap::Error::Bad(_) => Error::Refused(e.to_string()),
            _ => Error::Connection(e.to_string()),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Connection(e.to_string())
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Refused(e.to_string())
    }
}

type Result<T> = std::result::Result<T, Error>;

trait ReadWrite: Read + Write + Send {}
impl<T: Read + Write + Send> ReadWrite for T {}

/// A connection that never waits forever.
pub struct Stream {
    socket: TcpStream,
    io: Box<dyn ReadWrite>,
}

impl Read for Stream {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.io.read(buffer)
    }
}

impl Write for Stream {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.io.write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.io.flush()
    }
}

impl SetReadTimeout for Stream {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> imap::Result<()> {
        #[cfg(target_os = "android")]
        crate::shell::keep_alive(&self.socket);
        Ok(self.socket.set_read_timeout(timeout.or(Some(TIMEOUT)))?)
    }
}

struct Permission(String);

impl Authenticator for Permission {
    type Response = String;

    fn process(&self, challenge: &[u8]) -> String {
        // Anything the server says here is an error, which it completes after an empty answer.
        if challenge.is_empty() { self.0.clone() } else { String::new() }
    }
}

/// Connects and signs in.
pub fn connect(account: &Account, password: &str) -> Result<Session> {
    let server = &account.imap;
    let mut addresses = (server.host.as_str(), server.port).to_socket_addrs()?;
    let address = addresses.next().ok_or(Error::Connection(server.host.clone()))?;
    let socket = TcpStream::connect_timeout(&address, Duration::from_secs(20))?;
    socket.set_read_timeout(Some(TIMEOUT))?;
    socket.set_write_timeout(Some(TIMEOUT))?;
    if server.security == Security::StartTls {
        start_tls(&socket)?;
    }
    let io: Box<dyn ReadWrite> = if server.security == Security::None {
        Box::new(socket.try_clone()?)
    } else {
        let tls = native_tls::TlsConnector::new().map_err(|e| Error::Refused(e.to_string()))?;
        let stream = tls.connect(&server.host, socket.try_clone()?);
        Box::new(stream.map_err(|e| Error::Connection(e.to_string()))?)
    };
    let mut client = Client::new(Stream { socket, io });
    if server.security != Security::StartTls {
        client.read_greeting()?;
    }
    let session = if account.auth == Auth::Password {
        client.login(&account.user, password)
    } else {
        let answer = format!("user={}\x01auth=Bearer {password}\x01\x01", account.user);
        client.authenticate("XOAUTH2", &Permission(answer))
    };
    session.map_err(|(e, _)| e.into())
}

fn start_tls(mut socket: &TcpStream) -> Result<()> {
    let mut lines = BufReader::new(socket).lines();
    lines.next().transpose()?; // the greeting
    socket.write_all(b"a STARTTLS\r\n")?;
    for line in lines {
        match line?.split_once(' ') {
            Some(("a", answer)) if answer.starts_with("OK") => return Ok(()),
            Some(("a", answer)) => return Err(Error::Refused(answer.into())),
            _ => {}
        }
    }
    Err(Error::Connection("STARTTLS".into()))
}

/// Starts the threads of an account. They end when the account is removed, or when what this
/// returns is gone, because the account was started again with another password.
pub fn start(shared: &Arc<Shared>, account: i64) -> Sender<Job> {
    let (jobs, received) = channel();
    let for_watching = shared.clone();
    let for_working = shared.clone();
    let is_over = Arc::new(AtomicBool::new(false));
    let was_replaced = is_over.clone();
    std::thread::spawn(move || watch(&for_watching, account, &was_replaced));
    std::thread::spawn(move || {
        work(&for_working, account, received);
        is_over.store(true, Ordering::Relaxed);
    });
    jobs
}

fn open(shared: &Shared, account: i64) -> Result<Session> {
    let account = shared.store.account(account).ok_or(Error::Refused("no account".into()))?;
    let password = shared.password(&account).map_err(Error::Connection)?;
    connect(&account, &password)
}

fn watch(shared: &Shared, account: i64, is_over: &AtomicBool) {
    let mut pause = RETRY_AFTER;
    while !is_over.load(Ordering::Relaxed) {
        let began = Instant::now();
        let Err(e) = watch_until_it_fails(shared, account, is_over) else {
            return;
        };
        if is_over.load(Ordering::Relaxed) {
            return;
        }
        shared.log(&format!("account {account}: {e}"));
        if began.elapsed() > CHECK_ALL_EVERY {
            pause = RETRY_AFTER; // it was working until now
        } else {
            shared.send(Event::Connection { account, error: Some(e.to_string()) });
        }
        std::thread::sleep(pause);
        pause = (pause * 2).min(RETRY_AFTER_AT_MOST);
    }
}

/// Ends without an error only when the account was removed or started again.
fn watch_until_it_fails(shared: &Shared, account: i64, is_over: &AtomicBool) -> Result<()> {
    let mut session = open(shared, account)?;
    let can_wait = session.capabilities()?.has_str("IDLE");
    list_folders(&mut session, shared, account)?;
    shared.send(Event::Connection { account, error: None });
    loop {
        let folders = shared.store.folders(account);
        let Some(inbox) = folders.iter().find(|f| f.role == Some(Role::Inbox)) else {
            return Err(Error::Refused("no inbox".into()));
        };
        let inbox = inbox.id;
        sync(&mut session, shared, inbox)?;
        for folder in folders.iter().filter(|f| f.role.is_some() && f.id != inbox) {
            // One folder with a problem does not stop the others.
            match sync(&mut session, shared, folder.id) {
                Err(Error::Refused(e)) => shared.log(&format!("{}: {e}", folder.path)),
                result => result?,
            }
        }
        let next_check = Instant::now() + CHECK_ALL_EVERY;
        loop {
            // The inbox has to be the open folder, and this also gets what arrived meanwhile.
            sync(&mut session, shared, inbox)?;
            let left = next_check.saturating_duration_since(Instant::now());
            if left < Duration::from_secs(1) {
                break;
            }
            if can_wait {
                session.idle().timeout(left).keepalive(false).wait_while(stop_on_any)?;
            } else {
                std::thread::sleep(left.min(CHECK_INBOX_EVERY));
            }
            if is_over.load(Ordering::Relaxed) {
                return Ok(());
            }
        }
    }
}

fn work(shared: &Shared, account: i64, jobs: Receiver<Job>) {
    let mut session = None;
    for job in jobs {
        if shared.store.account(account).is_none() {
            return;
        }
        let was_open = session.is_some();
        let mut result = run(&mut session, shared, account, &job);
        // Servers close a connection that is not used for some time.
        if was_open && matches!(result, Err(Error::Connection(_))) {
            session = None;
            result = run(&mut session, shared, account, &job);
        }
        if let Err(Error::Connection(_)) = result {
            session = None;
        }
        if let Job::Sync(folder) = job {
            shared.send(Event::Synced(folder));
        }
        let error = result.err().map(|e| e.to_string());
        match (&job, error) {
            (Job::Append { is_draft: true, .. }, error) => {
                shared.send(Event::DraftSaved(error.map_or(Ok(()), Err)));
            }
            (_, Some(error)) => {
                shared.log(&format!("account {account}: {error}"));
                shared.send(Event::Failed(error));
            }
            _ => {}
        }
    }
}

fn run(session: &mut Option<Session>, shared: &Shared, account: i64, job: &Job) -> Result<()> {
    let session = match session {
        Some(session) => session,
        None => session.insert(open(shared, account)?),
    };
    match job {
        Job::Sync(folder) => sync(session, shared, *folder),
        Job::Older(folder) => older(session, shared, *folder),
        Job::Download(id) => download(session, shared, *id),
        Job::Flag { folder, uids, flag, on } => {
            session.select(encode_name(folder))?;
            let change = if *on { "+FLAGS.SILENT" } else { "-FLAGS.SILENT" };
            session.uid_store(set(uids), format!("{change} ({flag})"))?;
            Ok(())
        }
        Job::Move { folder, uids, to } => {
            session.select(encode_name(folder))?;
            let result = move_to(session, uids, to);
            if !matches!(result, Err(Error::Refused(_))) {
                return result;
            }
            // Most likely, the account has no such folder yet.
            session.create(encode_name(to))?;
            move_to(session, uids, to)?;
            list_folders(session, shared, account)?;
            sync_path(session, shared, account, to)
        }
        Job::Delete { folder, uids } => {
            session.select(encode_name(folder))?;
            delete(session, uids)
        }
        Job::Append { folder, raw, is_draft, replaces } => {
            let path = encode_name(folder);
            let append = |session: &mut Session| {
                let mut append = session.append(&path, raw);
                append.flag(Flag::Seen);
                if *is_draft {
                    append.flag(Flag::Draft);
                }
                append.finish()
            };
            if let Err(imap::Error::No(_)) = append(session) {
                session.create(&path)?;
                append(session)?;
                list_folders(session, shared, account)?;
            }
            if let Some(old) = replaces {
                session.select(&path)?;
                delete(session, &[*old])?;
            }
            sync_path(session, shared, account, folder)
        }
    }
}

fn sync_path(session: &mut Session, shared: &Shared, account: i64, path: &str) -> Result<()> {
    let folders = shared.store.folders(account);
    match folders.iter().find(|f| f.path == path) {
        Some(folder) => sync(session, shared, folder.id),
        None => Ok(()),
    }
}

fn move_to(session: &mut Session, uids: &[u32], to: &str) -> Result<()> {
    let to = encode_name(to);
    if session.capabilities()?.has_str("MOVE") {
        session.uid_mv(set(uids), to)?;
        return Ok(());
    }
    session.uid_copy(set(uids), to)?;
    delete(session, uids)
}

fn delete(session: &mut Session, uids: &[u32]) -> Result<()> {
    session.uid_store(set(uids), "+FLAGS.SILENT (\\Deleted)")?;
    if session.capabilities()?.has_str("UIDPLUS") {
        session.uid_expunge(set(uids))?;
    } else {
        session.expunge()?;
    }
    Ok(())
}

fn set(uids: &[u32]) -> String {
    uids.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}

/// Brings one folder in line with the server.
fn sync(session: &mut Session, shared: &Shared, folder: i64) -> Result<()> {
    let store = &shared.store;
    let Some(folder) = store.folder(folder) else {
        return Ok(());
    };
    let mailbox = session.select(encode_name(&folder.path))?;
    let uid_validity = mailbox.uid_validity.unwrap_or(0);
    if folder.uid_validity != uid_validity {
        store.reset_folder(folder.id, uid_validity)?;
    }
    let known = store.uids(folder.id);

    let query = "(UID FLAGS RFC822.SIZE)";
    // The first time, the last messages by position. Then, everything since the oldest one here.
    let first = mailbox.exists.saturating_sub(PAGE - 1).max(1);
    let by_position = known.len() < PAGE as usize;
    let fetches = match known.first_key_value() {
        _ if mailbox.exists == 0 => None,
        Some((oldest, _)) if !by_position => Some(session.uid_fetch(format!("{oldest}:*"), query)?),
        _ => Some(session.fetch(format!("{first}:*"), query)?),
    };
    let found: BTreeMap<u32, (bool, bool, u32)> =
        fetches.iter().flat_map(|f| f.iter()).filter_map(headline).collect();
    drop(fetches);

    let sees_all = mailbox.exists == 0 || (by_position && first == 1);
    let oldest_found = found.keys().next().copied().unwrap_or(0);
    let mut changed = false;
    for (&uid, &(seen, flagged)) in &known {
        match found.get(&uid) {
            Some(&(now_seen, now_flagged, _)) => {
                if (now_seen, now_flagged) != (seen, flagged) {
                    store.set_flags(folder.id, uid, now_seen, now_flagged)?;
                    changed = true;
                }
            }
            None if sees_all || uid >= oldest_found => {
                store.remove_uid(folder.id, uid)?;
                changed = true;
            }
            None => {}
        }
    }
    if sees_all && !folder.complete {
        store.set_complete(folder.id)?;
        changed = true;
    }
    if changed {
        shared.send(Event::Changed);
    }

    let new: Vec<_> = found.into_iter().filter(|(uid, _)| !known.contains_key(uid)).collect();
    let last_known = known.last_key_value().map(|(uid, _)| *uid);
    let summaries = add(session, shared, folder.id, new)?;
    if folder.role == Some(Role::Inbox)
        && let Some(last_known) = last_known
    {
        let arrived: Vec<_> =
            summaries.iter().filter(|(uid, seen, _)| *uid > last_known && !seen).collect();
        if let Some((_, _, latest)) = arrived.iter().max_by_key(|(uid, ..)| uid) {
            let from =
                if latest.from_name.is_empty() { &latest.from_email } else { &latest.from_name };
            shared.send(Event::NewMail {
                account: folder.account,
                count: arrived.len(),
                from: from.clone(),
                subject: latest.subject.clone(),
            });
        }
    }
    Ok(())
}

/// Number, read, starred and size.
fn headline(fetch: &Fetch) -> Option<(u32, (bool, bool, u32))> {
    let has = |flag: Flag| fetch.flags().contains(&flag);
    Some((fetch.uid?, (has(Flag::Seen), has(Flag::Flagged), fetch.size.unwrap_or(0))))
}

/// Downloads messages into the store, from the newest. Returns number, read and summary of each.
fn add(
    session: &mut Session,
    shared: &Shared,
    folder: i64,
    mut new: Vec<(u32, (bool, bool, u32))>,
) -> Result<Vec<(u32, bool, Summary)>> {
    new.sort_by_key(|(uid, _)| std::cmp::Reverse(*uid));
    let mut summaries = Vec::new();
    for batch in new.chunks(BATCH) {
        for whole in [true, false] {
            let part: Vec<_> =
                batch.iter().filter(|(_, (_, _, size))| (*size <= SMALL) == whole).collect();
            if part.is_empty() {
                continue;
            }
            let uids: Vec<u32> = part.iter().map(|(uid, _)| *uid).collect();
            let query = if whole {
                "(UID INTERNALDATE BODY.PEEK[])".into()
            } else {
                format!("(UID INTERNALDATE BODY.PEEK[]<0.{BEGINNING}>)")
            };
            for fetch in session.uid_fetch(set(&uids), query)?.iter() {
                let flags = part.iter().find(|(uid, _)| Some(*uid) == fetch.uid);
                let (Some((uid, (seen, flagged, _))), Some(raw)) = (flags, fetch.body()) else {
                    continue;
                };
                let received = fetch.internal_date().map_or(0, |d| d.timestamp());
                let summary = message::summary(raw, received);
                let raw = whole.then_some(raw);
                shared.store.add_message(folder, *uid, (*seen, *flagged), &summary, raw)?;
                summaries.push((*uid, *seen, summary));
            }
        }
        shared.send(Event::Changed);
    }
    Ok(summaries)
}

/// Downloads the messages that come before the oldest one here.
fn older(session: &mut Session, shared: &Shared, folder: i64) -> Result<()> {
    let store = &shared.store;
    let Some(folder) = store.folder(folder).filter(|f| !f.complete) else {
        return Ok(());
    };
    let oldest = store.uids(folder.id).first_key_value().map_or(0, |(uid, _)| *uid);
    if oldest > 1 {
        session.select(encode_name(&folder.path))?;
        let found: HashSet<u32> = session.uid_search(format!("UID 1:{}", oldest - 1))?;
        let mut found: Vec<u32> = found.into_iter().filter(|uid| *uid < oldest).collect();
        found.sort_by_key(|uid| std::cmp::Reverse(*uid));
        let is_last_page = found.len() <= PAGE as usize;
        found.truncate(PAGE as usize);
        if !found.is_empty() {
            let fetches = session.uid_fetch(set(&found), "(UID FLAGS RFC822.SIZE)")?;
            let new = fetches.iter().filter_map(headline).collect();
            add(session, shared, folder.id, new)?;
        }
        if !is_last_page {
            return Ok(());
        }
    }
    store.set_complete(folder.id)?;
    shared.send(Event::Changed);
    Ok(())
}

/// Downloads the whole of a message that has only its beginning in the store.
fn download(session: &mut Session, shared: &Shared, id: i64) -> Result<()> {
    let store = &shared.store;
    let Some(m) = store.message(id) else {
        return Ok(());
    };
    let Some(folder) = store.folder(m.folder) else {
        return Ok(());
    };
    session.select(encode_name(&folder.path))?;
    let fetches = session.uid_fetch(m.uid.to_string(), "(UID BODY.PEEK[])")?;
    if let Some(raw) = fetches.iter().find_map(|f| f.body().map(<[u8]>::to_vec)) {
        let summary = message::summary(&raw, m.date);
        store.add_message(m.folder, m.uid, (m.seen, m.flagged), &summary, Some(&raw))?;
        shared.send(Event::Downloaded(id));
    }
    Ok(())
}

fn list_folders(session: &mut Session, shared: &Shared, account: i64) -> Result<()> {
    let names = session.list(None, Some("*"))?;
    let shown: Vec<_> = names.iter().filter(|name| is_shown(name)).collect();
    let mut taken = Vec::new();
    let mut roles = vec![None; shown.len()];
    // What the server says goes before what the names suggest.
    for guess in [role_by_attribute, role_by_name] {
        for (name, role) in shown.iter().zip(&mut roles) {
            if role.is_none()
                && let Some(guess) = guess(name).filter(|guess| !taken.contains(guess))
            {
                taken.push(guess);
                *role = Some(guess);
            }
        }
    }
    let folders: Vec<_> = shown
        .iter()
        .zip(roles)
        .map(|(name, role)| {
            let path = decode_name(name.name());
            let delimiter = name.delimiter().unwrap_or("/");
            let shown = ["INBOX", "[Gmail]"]
                .iter()
                .find_map(|root| path.strip_prefix(root)?.strip_prefix(delimiter))
                .unwrap_or(&path)
                .replace(delimiter, "/");
            (path, shown, role)
        })
        .collect();
    shared.store.save_folders(account, &folders)?;
    shared.send(Event::Changed);
    Ok(())
}

/// Gmail's folder of starred messages is left out, because the app has its own.
fn is_shown(name: &Name) -> bool {
    use imap_proto::NameAttribute::*;
    !name.attributes().iter().any(|a| match a {
        NoSelect | Flagged => true,
        Extension(name) => name.eq_ignore_ascii_case("\\NonExistent"),
        _ => false,
    })
}

fn role_by_attribute(name: &Name) -> Option<Role> {
    use imap_proto::NameAttribute::*;
    if name.name().eq_ignore_ascii_case("INBOX") {
        return Some(Role::Inbox);
    }
    name.attributes().iter().find_map(|a| match a {
        Sent => Some(Role::Sent),
        Drafts => Some(Role::Drafts),
        All | Archive => Some(Role::Archive),
        Junk => Some(Role::Spam),
        Trash => Some(Role::Trash),
        _ => None,
    })
}

fn role_by_name(name: &Name) -> Option<Role> {
    let path = decode_name(name.name()).to_lowercase();
    let last = path.rsplit(name.delimiter().unwrap_or("/")).next()?;
    Some(match last {
        "sent"
        | "sent items"
        | "sent messages"
        | "sent mail"
        | "enviados"
        | "itens enviados"
        | "enviadas"
        | "elementos enviados"
        | "gesendet"
        | "gesendete elemente"
        | "envoyés"
        | "éléments envoyés"
        | "已发送"
        | "送信済み"
        | "보낸편지함" => Role::Sent,
        "drafts" | "draft" | "rascunhos" | "borradores" | "entwürfe" | "brouillons" | "草稿箱"
        | "下書き" | "임시보관함" => Role::Drafts,
        "archive" | "archives" | "arquivo" | "arquivo morto" | "archivo" | "archiv" | "归档"
        | "アーカイブ" | "보관함" => Role::Archive,
        "spam"
        | "junk"
        | "junk e-mail"
        | "junk email"
        | "lixo eletrônico"
        | "correo no deseado"
        | "courrier indésirable"
        | "垃圾邮件"
        | "迷惑メール"
        | "스팸함" => Role::Spam,
        "trash" | "deleted" | "deleted items" | "deleted messages" | "lixeira"
        | "itens excluídos" | "papelera" | "papierkorb" | "corbeille" | "已删除" | "ゴミ箱"
        | "휴지통" => Role::Trash,
        _ => return None,
    })
}

/// Where an account without a folder of this kind gets one.
pub fn default_path(folders: &[Folder], role: Role) -> String {
    let name = match role {
        Role::Inbox => "INBOX",
        Role::Sent => "Sent",
        Role::Drafts => "Drafts",
        Role::Archive => "Archive",
        Role::Spam => "Junk",
        Role::Trash => "Trash",
    };
    // Some servers only accept folders inside the inbox.
    let root = ["INBOX.", "INBOX/"].into_iter().find(|root| {
        let mut others = folders.iter().filter(|f| f.path != "INBOX").peekable();
        others.peek().is_some() && others.all(|f| f.path.starts_with(root))
    });
    format!("{}{name}", root.unwrap_or(""))
}

const BASE64: GeneralPurpose = GeneralPurpose::new(&IMAP_MUTF7, NO_PAD);

/// IMAP writes "São" as "S&AOM-o". The text between "&" and "-" is UTF-16 in base 64.
fn decode_name(name: &str) -> String {
    let mut out = String::new();
    let mut rest = name;
    while let Some((before, after)) = rest.split_once('&') {
        out += before;
        let (coded, after) = after.split_once('-').unwrap_or((after, ""));
        let bytes = BASE64.decode(coded).unwrap_or_default();
        let wide: Vec<u16> =
            bytes.as_chunks().0.iter().map(|pair| u16::from_be_bytes(*pair)).collect();
        out += if coded.is_empty() { "&".into() } else { String::from_utf16_lossy(&wide) }.as_str();
        rest = after;
    }
    out + rest
}

fn encode_name(name: &str) -> String {
    let mut out = String::new();
    let mut special = Vec::new();
    // The end is one more turn, to write what is left.
    for c in name.chars().map(Some).chain([None]) {
        match c {
            Some(c) if !(' '..='~').contains(&c) => {
                special.extend(c.encode_utf16(&mut [0; 2]).iter().flat_map(|u| u.to_be_bytes()));
                continue;
            }
            _ if !special.is_empty() => {
                out += &format!("&{}-", BASE64.encode(std::mem::take(&mut special)));
            }
            _ => {}
        }
        match c {
            Some('&') => out += "&-",
            Some(c) => out.push(c),
            None => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_names_survive_the_trip() {
        assert_eq!(decode_name("Lixo eletr&APQ-nico"), "Lixo eletrônico");
        assert_eq!(encode_name("Lixo eletrônico"), "Lixo eletr&APQ-nico");
        for name in ["INBOX", "Tom & Jerry", "ゴミ箱/仕事", "Ação", "a😀b"] {
            assert_eq!(decode_name(&encode_name(name)), name);
        }
    }

    #[test]
    fn new_folders_go_where_the_server_keeps_them() {
        let folders = |paths: &[&str]| -> Vec<Folder> {
            let folder = |path: &&str| Folder {
                id: 0,
                account: 0,
                path: path.to_string(),
                name: path.to_string(),
                role: None,
                uid_validity: 0,
                complete: false,
            };
            paths.iter().map(folder).collect()
        };
        assert_eq!(default_path(&folders(&["INBOX", "INBOX.Work"]), Role::Trash), "INBOX.Trash");
        assert_eq!(default_path(&folders(&["INBOX", "Work"]), Role::Trash), "Trash");
        assert_eq!(default_path(&folders(&["INBOX"]), Role::Spam), "Junk");
    }
}
