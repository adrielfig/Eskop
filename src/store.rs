//! The mail kept on this PC, in one SQLite file beside the program.

use crate::account::{Account, Auth, Security, Server};
use crate::message::{Summary, fold};
use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, OptionalExtension, Result, Row, ToSql, params, params_from_iter};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS accounts (
    id INTEGER PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    user TEXT NOT NULL,
    auth TEXT NOT NULL,
    secret BLOB NOT NULL,
    imap_host TEXT NOT NULL, imap_port INTEGER NOT NULL, imap_security TEXT NOT NULL,
    smtp_host TEXT NOT NULL, smtp_port INTEGER NOT NULL, smtp_security TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS folders (
    id INTEGER PRIMARY KEY,
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    path TEXT NOT NULL,
    name TEXT NOT NULL,
    role TEXT,
    uid_validity INTEGER NOT NULL DEFAULT 0,
    complete INTEGER NOT NULL DEFAULT 0,
    UNIQUE (account, path)
);
CREATE TABLE IF NOT EXISTS messages (
    id INTEGER PRIMARY KEY,
    folder INTEGER NOT NULL REFERENCES folders ON DELETE CASCADE,
    uid INTEGER NOT NULL,
    message_id TEXT NOT NULL,
    thread TEXT NOT NULL,
    from_name TEXT NOT NULL,
    from_email TEXT NOT NULL,
    recipients TEXT NOT NULL,
    subject TEXT NOT NULL,
    preview TEXT NOT NULL,
    date INTEGER NOT NULL,
    seen INTEGER NOT NULL,
    flagged INTEGER NOT NULL,
    attachments INTEGER NOT NULL,
    search TEXT NOT NULL,
    raw BLOB,
    UNIQUE (folder, uid)
);
CREATE TABLE IF NOT EXISTS labels (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE,
    color INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS labeled (
    label INTEGER NOT NULL REFERENCES labels ON DELETE CASCADE,
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    thread TEXT NOT NULL,
    PRIMARY KEY (label, account, thread)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS colors (
    email TEXT PRIMARY KEY,
    color INTEGER NOT NULL
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS messages_by_thread ON messages (thread);
CREATE INDEX IF NOT EXISTS messages_by_message_id ON messages (message_id);
";

/// The folders that every account has, whatever their names are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Inbox,
    Sent,
    Drafts,
    Archive,
    Spam,
    Trash,
}

impl Role {
    pub const ALL: [Role; 6] =
        [Role::Inbox, Role::Sent, Role::Drafts, Role::Archive, Role::Spam, Role::Trash];

    pub fn key(self) -> &'static str {
        match self {
            Role::Inbox => "inbox",
            Role::Sent => "sent",
            Role::Drafts => "drafts",
            Role::Archive => "archive",
            Role::Spam => "spam",
            Role::Trash => "trash",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Folder {
    pub id: i64,
    pub account: i64,
    pub path: String,
    pub name: String,
    pub role: Option<Role>,
    pub uid_validity: u32,
    /// Every message of the server is here, down to the oldest.
    pub complete: bool,
}

#[derive(Clone, Debug)]
pub struct Message {
    pub id: i64,
    pub account: i64,
    pub folder: i64,
    pub uid: u32,
    pub message_id: String,
    pub thread: String,
    pub from_name: String,
    pub from_email: String,
    pub recipients: String,
    pub subject: String,
    pub preview: String,
    pub date: i64,
    pub seen: bool,
    pub flagged: bool,
    pub attachments: bool,
}

/// A line of the list: the latest message of a conversation, and how many there are.
pub struct Conversation {
    pub latest: Message,
    pub count: u32,
}

/// What the list shows.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Role(Role),
    Folder(i64),
    Label(i64),
    Starred,
}

/// A name with a color, given to conversations. Labels are only on this PC.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub id: i64,
    pub name: String,
    /// One of the colors in `style.css`.
    pub color: u32,
}

/// What a search looks for. What is empty does not count.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Search {
    /// Words that can be anywhere in the message.
    pub text: String,
    pub from: String,
    pub to: String,
    pub subject: String,
    /// The key of a role, or empty for everything but spam and trash.
    pub role: String,
    /// Days such as "2026-12-25", both included.
    pub after: String,
    pub before: String,
    pub attachments: bool,
    pub unread: bool,
    pub starred: bool,
}

impl Search {
    pub fn is_empty(&self) -> bool {
        *self == Search::default()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Order {
    #[default]
    Newest,
    Oldest,
    Unread,
}

impl Order {
    pub const ALL: [Order; 3] = [Order::Newest, Order::Oldest, Order::Unread];

    pub fn key(self) -> &'static str {
        match self {
            Order::Newest => "newest",
            Order::Oldest => "oldest",
            Order::Unread => "unread",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL.into_iter().find(|o| o.key() == key).unwrap_or_default()
    }
}

/// What to list, and how.
pub struct Query<'a> {
    pub account: Option<i64>,
    pub place: Place,
    pub search: &'a Search,
    pub order: Order,
    /// One line for each conversation, and not for each message.
    pub grouped: bool,
    pub limit: u32,
}

pub struct Store(Mutex<Connection>);

const MESSAGE: &str = "m.id, f.account, m.folder, m.uid, m.message_id, m.thread, m.from_name,
    m.from_email, m.recipients, m.subject, m.preview, m.date, m.seen, m.flagged, m.attachments";

fn message(row: &Row) -> Result<Message> {
    Ok(Message {
        id: row.get(0)?,
        account: row.get(1)?,
        folder: row.get(2)?,
        uid: row.get(3)?,
        message_id: row.get(4)?,
        thread: row.get(5)?,
        from_name: row.get(6)?,
        from_email: row.get(7)?,
        recipients: row.get(8)?,
        subject: row.get(9)?,
        preview: row.get(10)?,
        date: row.get(11)?,
        seen: row.get(12)?,
        flagged: row.get(13)?,
        attachments: row.get(14)?,
    })
}

fn folder(row: &Row) -> Result<Folder> {
    let role: Option<String> = row.get(4)?;
    Ok(Folder {
        id: row.get(0)?,
        account: row.get(1)?,
        path: row.get(2)?,
        name: row.get(3)?,
        role: Role::ALL.into_iter().find(|r| Some(r.key()) == role.as_deref()),
        uid_validity: row.get(5)?,
        complete: row.get(6)?,
    })
}

fn label(row: &Row) -> Result<Label> {
    Ok(Label { id: row.get(0)?, name: row.get(1)?, color: row.get(2)? })
}

fn account(row: &Row) -> Result<Account> {
    let server = |at: usize| {
        Ok::<_, rusqlite::Error>(Server {
            host: row.get(at)?,
            port: row.get(at + 1)?,
            security: Security::from_key(&row.get::<_, String>(at + 2)?),
        })
    };
    Ok(Account {
        id: row.get(0)?,
        email: row.get(1)?,
        name: row.get(2)?,
        user: row.get(3)?,
        auth: Auth::from_key(&row.get::<_, String>(4)?),
        secret: row.get(5)?,
        imap: server(6)?,
        smtp: server(9)?,
    })
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        Self::with(Connection::open(path)?)
    }

    fn with(db: Connection) -> Result<Self> {
        db.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;",
        )?;
        db.execute_batch(SCHEMA)?;
        let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC;
        db.create_scalar_function("fold", 1, flags, |c| Ok(fold(c.get_raw(0).as_str()?)))?;
        Ok(Store(Mutex::new(db)))
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().unwrap()
    }

    fn all<T>(&self, sql: &str, values: &[&dyn ToSql], read: fn(&Row) -> Result<T>) -> Vec<T> {
        let db = self.db();
        let read_all =
            || -> Result<Vec<T>> { db.prepare_cached(sql)?.query_map(values, read)?.collect() };
        read_all().unwrap_or_else(|e| {
            debug_assert!(false, "{e}");
            Vec::new()
        })
    }

    pub fn accounts(&self) -> Vec<Account> {
        self.all("SELECT * FROM accounts ORDER BY id", &[], account)
    }

    pub fn account(&self, id: i64) -> Option<Account> {
        self.all("SELECT * FROM accounts WHERE id = ?", &[&id], account).pop()
    }

    /// Adds the account, or changes the one with the same address. Returns its id.
    pub fn save_account(&self, a: &Account) -> Result<i64> {
        self.db().query_row(
            "INSERT INTO accounts (email, name, user, auth, secret, imap_host, imap_port,
                imap_security, smtp_host, smtp_port, smtp_security)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (email) DO UPDATE SET name = excluded.name, user = excluded.user,
                auth = excluded.auth, secret = excluded.secret, imap_host = excluded.imap_host,
                imap_port = excluded.imap_port, imap_security = excluded.imap_security,
                smtp_host = excluded.smtp_host, smtp_port = excluded.smtp_port,
                smtp_security = excluded.smtp_security
             RETURNING id",
            params![
                a.email,
                a.name,
                a.user,
                a.auth.key(),
                a.secret,
                a.imap.host,
                a.imap.port,
                a.imap.security.key(),
                a.smtp.host,
                a.smtp.port,
                a.smtp.security.key(),
            ],
            |row| row.get(0),
        )
    }

    pub fn save_secret(&self, account: i64, secret: &[u8]) -> Result<()> {
        self.db()
            .execute("UPDATE accounts SET secret = ? WHERE id = ?", params![secret, account])
            .map(|_| ())
    }

    pub fn remove_account(&self, id: i64) -> Result<()> {
        let db = self.db();
        db.execute("DELETE FROM accounts WHERE id = ?", [id])?;
        db.execute_batch("VACUUM")
    }

    pub fn folders(&self, account: i64) -> Vec<Folder> {
        self.all(
            "SELECT * FROM folders WHERE account = ? ORDER BY name COLLATE NOCASE",
            &[&account],
            folder,
        )
    }

    pub fn folder(&self, id: i64) -> Option<Folder> {
        self.all("SELECT * FROM folders WHERE id = ?", &[&id], folder).pop()
    }

    pub fn folder_with(&self, account: i64, role: Role) -> Option<Folder> {
        self.folders(account).into_iter().find(|f| f.role == Some(role))
    }

    /// Brings the folders in line with those of the server: path, name and role.
    pub fn save_folders(
        &self,
        account: i64,
        found: &[(String, String, Option<Role>)],
    ) -> Result<()> {
        let mut db = self.db();
        let change = db.transaction()?;
        for (path, name, role) in found {
            change.execute(
                "INSERT INTO folders (account, path, name, role) VALUES (?, ?, ?, ?)
                 ON CONFLICT (account, path) DO UPDATE SET name = excluded.name, role = excluded.role",
                params![account, path, name, role.map(Role::key)],
            )?;
        }
        let known: Vec<(i64, String)> = change
            .prepare("SELECT id, path FROM folders WHERE account = ?")?
            .query_map([account], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_>>()?;
        for (id, path) in known {
            if !found.iter().any(|(p, ..)| *p == path) {
                change.execute("DELETE FROM folders WHERE id = ?", [id])?;
            }
        }
        change.commit()
    }

    /// Empties a folder whose messages were numbered again by the server.
    pub fn reset_folder(&self, folder: i64, uid_validity: u32) -> Result<()> {
        let db = self.db();
        db.execute("DELETE FROM messages WHERE folder = ?", [folder])?;
        db.execute(
            "UPDATE folders SET uid_validity = ?, complete = 0 WHERE id = ?",
            params![uid_validity, folder],
        )?;
        Ok(())
    }

    pub fn set_complete(&self, folder: i64) -> Result<()> {
        self.db().execute("UPDATE folders SET complete = 1 WHERE id = ?", [folder]).map(|_| ())
    }

    /// The numbers of the messages in a folder, and whether each is read and starred.
    pub fn uids(&self, folder: i64) -> BTreeMap<u32, (bool, bool)> {
        let sql = "SELECT uid, seen, flagged FROM messages WHERE folder = ?";
        let read = |row: &Row| Ok((row.get(0)?, (row.get(1)?, row.get(2)?)));
        self.all(sql, &[&folder], read).into_iter().collect()
    }

    pub fn set_flags(&self, folder: i64, uid: u32, seen: bool, flagged: bool) -> Result<()> {
        self.db()
            .execute(
                "UPDATE messages SET seen = ?, flagged = ? WHERE folder = ? AND uid = ?",
                params![seen, flagged, folder, uid],
            )
            .map(|_| ())
    }

    pub fn remove_uid(&self, folder: i64, uid: u32) -> Result<()> {
        self.db()
            .execute("DELETE FROM messages WHERE folder = ? AND uid = ?", params![folder, uid])
            .map(|_| ())
    }

    /// `raw` is the whole message, or None while only its beginning was downloaded.
    pub fn add_message(
        &self,
        folder: i64,
        uid: u32,
        (seen, flagged): (bool, bool),
        s: &Summary,
        raw: Option<&[u8]>,
    ) -> Result<()> {
        let db = self.db();
        // Some apps name only the message they answer, and not the one that began it all.
        let root: Option<String> = db
            .prepare_cached("SELECT thread FROM messages WHERE message_id = ? LIMIT 1")?
            .query_row([&s.thread], |row| row.get(0))
            .optional()?;
        db.prepare_cached(
            "INSERT INTO messages (folder, uid, message_id, thread, from_name, from_email,
                recipients, subject, preview, date, seen, flagged, attachments, search, raw)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (folder, uid) DO UPDATE SET preview = excluded.preview,
                attachments = excluded.attachments, search = excluded.search,
                raw = COALESCE(excluded.raw, raw)",
        )?
        .execute(params![
            folder,
            uid,
            s.message_id,
            root.as_ref().unwrap_or(&s.thread),
            s.from_name,
            s.from_email,
            s.recipients,
            s.subject,
            s.preview,
            s.date,
            seen,
            flagged,
            s.attachments,
            s.search,
            raw,
        ])?;
        Ok(())
    }

    pub fn message(&self, id: i64) -> Option<Message> {
        let sql = format!(
            "SELECT {MESSAGE} FROM messages m JOIN folders f ON f.id = m.folder WHERE m.id = ?"
        );
        self.all(&sql, &[&id], message).pop()
    }

    pub fn raw(&self, id: i64) -> Option<Vec<u8>> {
        self.all("SELECT raw FROM messages WHERE id = ?", &[&id], |row| row.get(0)).pop().flatten()
    }

    pub fn conversations(&self, q: &Query) -> Vec<Conversation> {
        let mut filters = Vec::new();
        let mut values: Vec<Box<dyn ToSql>> = Vec::new();
        if let Some(account) = q.account {
            filters.push("f.account = ?");
            values.push(Box::new(account));
        }
        let s = q.search;
        match q.place {
            // A search looks everywhere.
            _ if !s.is_empty() => {
                if s.role.is_empty() {
                    filters.push("COALESCE(f.role, '') NOT IN ('spam', 'trash')");
                }
                let texts = [
                    ("f.role = ?", s.role.clone()),
                    ("instr(fold(m.from_name || ' ' || m.from_email), ?) > 0", fold(&s.from)),
                    ("instr(fold(m.recipients), ?) > 0", fold(&s.to)),
                    ("instr(fold(m.subject), ?) > 0", fold(&s.subject)),
                    ("m.date >= unixepoch(?, 'utc')", s.after.clone()),
                    ("m.date < unixepoch(?, '+1 day', 'utc')", s.before.clone()),
                ];
                let words = fold(&s.text);
                let words = words.split_whitespace().map(|w| ("instr(m.search, ?) > 0", w.into()));
                for (filter, value) in words.chain(texts) {
                    if !value.trim().is_empty() {
                        filters.push(filter);
                        values.push(Box::new(value.trim().to_string()));
                    }
                }
                let marks = [
                    (s.attachments, "m.attachments"),
                    (s.unread, "m.seen = 0"),
                    (s.starred, "m.flagged"),
                ];
                filters.extend(marks.into_iter().filter(|(on, _)| *on).map(|(_, filter)| filter));
            }
            Place::Label(label) => {
                filters.push(
                    "COALESCE(f.role, '') NOT IN ('spam', 'trash') AND EXISTS (SELECT 1 FROM labeled l
                        WHERE l.label = ? AND l.account = f.account AND l.thread = m.thread)",
                );
                values.push(Box::new(label));
            }
            Place::Role(role) => {
                filters.push("f.role = ?");
                values.push(Box::new(role.key()));
            }
            Place::Folder(folder) => {
                filters.push("f.id = ?");
                values.push(Box::new(folder));
            }
            Place::Starred => {
                filters.push("m.flagged AND COALESCE(f.role, '') NOT IN ('spam', 'trash')");
            }
        }
        values.push(Box::new(q.limit));
        let group = if q.grouped { "f.account, m.thread" } else { "m.id" };
        let order = match q.order {
            Order::Newest => "MAX(m.date) DESC",
            Order::Oldest => "MAX(m.date)",
            Order::Unread => "SUM(m.seen = 0) = 0, MAX(m.date) DESC",
        };
        // With MAX as the only function of its kind, SQLite takes the other columns from the
        // latest message of each group.
        let sql = format!(
            "SELECT {MESSAGE}, MAX(m.date), COUNT(DISTINCT m.message_id), SUM(m.seen = 0),
                SUM(m.flagged), SUM(m.attachments)
             FROM messages m JOIN folders f ON f.id = m.folder WHERE {}
             GROUP BY {group} ORDER BY {order} LIMIT ?",
            filters.join(" AND ")
        );
        let read = |row: &Row| {
            let mut latest = message(row)?;
            latest.seen = row.get::<_, u32>(17)? == 0;
            latest.flagged = row.get::<_, u32>(18)? > 0;
            latest.attachments = row.get::<_, u32>(19)? > 0;
            Ok(Conversation { latest, count: row.get(16)? })
        };
        let values: Vec<&dyn ToSql> = values.iter().map(|v| v.as_ref()).collect();
        self.all(&sql, &values, read)
    }

    /// Every message of a conversation, from the oldest, with those of other folders included.
    pub fn conversation(&self, of: &Message) -> Vec<Message> {
        let sql = format!(
            "SELECT {MESSAGE} FROM messages m JOIN folders f ON f.id = m.folder
             WHERE f.account = ? AND m.thread = ?
                AND (f.id = ? OR COALESCE(f.role, '') NOT IN ('spam', 'trash', 'drafts'))
             ORDER BY m.date, f.id <> ?"
        );
        let mut messages =
            self.all(&sql, &[&of.account, &of.thread, &of.folder, &of.folder], message);
        // Gmail keeps a message in several folders at once.
        let mut shown: Vec<String> = Vec::new();
        messages.retain(|m| {
            let is_new = !shown.contains(&m.message_id);
            shown.push(m.message_id.clone());
            is_new
        });
        messages
    }

    /// The messages of the same conversations that are in the same folders.
    pub fn with_conversations(&self, ids: &[i64]) -> Vec<Message> {
        if ids.is_empty() {
            return Vec::new();
        }
        let sql = format!(
            "SELECT {MESSAGE} FROM messages m JOIN folders f ON f.id = m.folder
             WHERE (m.folder, m.thread) IN (SELECT folder, thread FROM messages WHERE id IN ({}))",
            marks(ids.len())
        );
        let values: Vec<&dyn ToSql> = ids.iter().map(|id| id as &dyn ToSql).collect();
        self.all(&sql, &values, message)
    }

    pub fn labels(&self) -> Vec<Label> {
        self.all("SELECT id, name, color FROM labels ORDER BY name", &[], label)
    }

    pub fn labels_of(&self, m: &Message) -> Vec<Label> {
        let sql = "SELECT id, name, color FROM labels JOIN labeled ON label = id
             WHERE account = ? AND thread = ? ORDER BY name";
        self.all(sql, &[&m.account, &m.thread], label)
    }

    /// Changes a label, or makes a new one. Returns its id.
    pub fn save_label(&self, id: Option<i64>, name: &str, color: u32) -> Result<i64> {
        self.db().query_row(
            "INSERT INTO labels (id, name, color) VALUES (?, ?, ?)
             ON CONFLICT (id) DO UPDATE SET name = excluded.name, color = excluded.color
             ON CONFLICT (name) DO UPDATE SET color = excluded.color RETURNING id",
            params![id, name, color],
            |row| row.get(0),
        )
    }

    pub fn remove_label(&self, id: i64) -> Result<()> {
        self.db().execute("DELETE FROM labels WHERE id = ?", [id]).map(|_| ())
    }

    /// Gives a label to the conversations of the messages, or takes it from them.
    pub fn set_label(&self, label: i64, messages: &[Message], on: bool) -> Result<()> {
        let sql = if on {
            "INSERT OR IGNORE INTO labeled (label, account, thread) VALUES (?, ?, ?)"
        } else {
            "DELETE FROM labeled WHERE label = ? AND account = ? AND thread = ?"
        };
        for m in messages {
            self.db().execute(sql, params![label, m.account, m.thread])?;
        }
        Ok(())
    }

    /// The color that the person chose for an address.
    pub fn color(&self, email: &str) -> Option<u32> {
        self.all("SELECT color FROM colors WHERE email = ?", &[&email], |row| row.get(0)).pop()
    }

    /// The name that others see, and the color in the window.
    pub fn save_look(&self, account: &Account, name: &str, color: u32) -> Result<()> {
        let db = self.db();
        db.execute("UPDATE accounts SET name = ? WHERE id = ?", params![name, account.id])?;
        let sql = "INSERT OR REPLACE INTO colors (email, color) VALUES (?, ?)";
        db.execute(sql, params![account.email, color]).map(|_| ())
    }

    pub fn set_seen(&self, messages: &[Message], seen: bool) -> Result<()> {
        self.change_messages("UPDATE messages SET seen = ? WHERE id IN", Some(seen), messages)
    }

    pub fn set_flagged(&self, messages: &[Message], flagged: bool) -> Result<()> {
        self.change_messages("UPDATE messages SET flagged = ? WHERE id IN", Some(flagged), messages)
    }

    pub fn remove_messages(&self, messages: &[Message]) -> Result<()> {
        self.change_messages("DELETE FROM messages WHERE id IN", None, messages)
    }

    fn change_messages(&self, sql: &str, value: Option<bool>, messages: &[Message]) -> Result<()> {
        let sql = format!("{sql} ({})", marks(messages.len()));
        let values = value.map(i64::from).into_iter().chain(messages.iter().map(|m| m.id));
        self.db().execute(&sql, params_from_iter(values)).map(|_| ())
    }

    /// How many conversations have something to read, by folder.
    pub fn unread(&self) -> BTreeMap<i64, u32> {
        let sql =
            "SELECT folder, COUNT(DISTINCT thread) FROM messages WHERE seen = 0 GROUP BY folder";
        self.all(sql, &[], |row| Ok((row.get(0)?, row.get(1)?))).into_iter().collect()
    }

    /// The people who wrote most often and match the text: name and address.
    pub fn contacts(&self, text: &str) -> Vec<(String, String)> {
        let sql = "SELECT from_name, from_email FROM messages
             WHERE instr(lower(from_name || ' ' || from_email), ?) > 0
             GROUP BY from_email ORDER BY COUNT(*) DESC LIMIT 6";
        self.all(sql, &[&text.to_lowercase()], |row| Ok((row.get(0)?, row.get(1)?)))
    }
}

fn marks(count: usize) -> String {
    vec!["?"; count].join(", ")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::message::summary;

    /// A store with one account and its inbox, archive and trash.
    pub fn sample() -> (Store, i64) {
        let store = Store::with(Connection::open_in_memory().unwrap()).unwrap();
        let account = store.save_account(&Account::sample()).unwrap();
        let folders = [
            ("INBOX", Some(Role::Inbox)),
            ("Archive", Some(Role::Archive)),
            ("Trash", Some(Role::Trash)),
            ("Work", None),
        ];
        let folders = folders.map(|(path, role)| (path.into(), path.into(), role));
        store.save_folders(account, &folders).unwrap();
        (store, account)
    }

    /// The inbox, or what a search finds.
    pub fn list(store: &Store, search: &Search) -> Vec<Conversation> {
        store.conversations(&Query {
            account: None,
            place: Place::Role(Role::Inbox),
            search,
            order: Order::Newest,
            grouped: true,
            limit: 50,
        })
    }

    pub fn add(store: &Store, folder: i64, uid: u32, id: &str, replies_to: &str, subject: &str) {
        let raw = format!(
            "From: Ana <ana@example.com>\r\nTo: me@example.com\r\nSubject: {subject}\r\n\
             Date: Fri, 25 Dec 2026 10:00:{uid:02} +0000\r\nMessage-ID: <{id}>\r\n\
             In-Reply-To: {replies_to}\r\n\r\nHello from {id}"
        );
        let summary = summary(raw.as_bytes(), 0);
        store.add_message(folder, uid, (false, false), &summary, Some(raw.as_bytes())).unwrap();
    }

    #[test]
    fn replies_join_the_conversation() {
        let (store, account) = sample();
        let inbox = store.folder_with(account, Role::Inbox).unwrap().id;
        let archive = store.folder_with(account, Role::Archive).unwrap().id;
        add(&store, inbox, 1, "a@x", "", "Lunch");
        add(&store, archive, 1, "b@x", "<a@x>", "Re: Lunch");
        add(&store, inbox, 2, "c@x", "<b@x>", "Re: Lunch");
        add(&store, inbox, 3, "d@x", "", "Other");

        let list = list(&store, &Search::default());
        let found: Vec<_> = list.iter().map(|c| (c.latest.subject.as_str(), c.count)).collect();
        assert_eq!(found, [("Other", 1), ("Re: Lunch", 2)]);
        assert_eq!(list[1].latest.message_id, "c@x");

        let messages = store.conversation(&list[1].latest);
        let ids: Vec<_> = messages.iter().map(|m| m.message_id.as_str()).collect();
        assert_eq!(ids, ["a@x", "b@x", "c@x"]);
        assert_eq!(store.with_conversations(&[list[1].latest.id]).len(), 2);
        assert_eq!(store.unread()[&inbox], 2);
    }

    #[test]
    fn search_ignores_case_and_accents() {
        let (store, account) = sample();
        let work = store.folders(account).into_iter().find(|f| f.role.is_none()).unwrap().id;
        add(&store, work, 1, "a@x", "", "Reunião às 10h");
        let find =
            |text: &str| list(&store, &Search { text: text.into(), ..Default::default() }).len();
        assert_eq!(find("REUNIAO ana"), 1);
        assert_eq!(find("reunião hello"), 1);
        assert_eq!(find("reunião bob"), 0);
    }

    #[test]
    fn filters_narrow_a_search() {
        let (store, account) = sample();
        let inbox = store.folder_with(account, Role::Inbox).unwrap().id;
        add(&store, inbox, 1, "a@x", "", "Conta de Água");
        let all = Search::default;
        let finds = |search: Search| list(&store, &search).len() == 1;
        assert!(finds(Search { from: "ANA".into(), subject: "agua".into(), ..all() }));
        assert!(finds(Search { to: "me@".into(), unread: true, ..all() }));
        assert!(finds(Search { after: "2026-12-24".into(), before: "2026-12-26".into(), ..all() }));
        assert!(finds(Search { role: "inbox".into(), ..all() }));
        assert!(!finds(Search { role: "sent".into(), ..all() }));
        assert!(!finds(Search { before: "2026-12-23".into(), ..all() }));
        assert!(!finds(Search { starred: true, ..all() }));
        assert!(!finds(Search { attachments: true, ..all() }));
    }

    #[test]
    fn labels_stay_with_the_conversation() {
        let (store, account) = sample();
        let inbox = store.folder_with(account, Role::Inbox).unwrap().id;
        add(&store, inbox, 1, "a@x", "", "Lunch");
        let m = list(&store, &Search::default()).remove(0).latest;
        let label = store.save_label(None, "Home", 2).unwrap();
        assert_eq!(store.save_label(None, "home", 3).unwrap(), label);
        assert_eq!(store.save_label(Some(label), "House", 4).unwrap(), label);
        store.set_label(label, std::slice::from_ref(&m), true).unwrap();
        // An answer that arrives later has it too.
        add(&store, inbox, 2, "b@x", "<a@x>", "Re: Lunch");
        let answer = list(&store, &Search::default()).remove(0).latest;
        assert_eq!(store.labels_of(&answer), [Label { id: label, name: "House".into(), color: 4 }]);
        store.set_label(label, &[m], false).unwrap();
        assert!(store.labels_of(&answer).is_empty());
    }

    #[test]
    fn a_folder_gone_from_the_server_takes_its_messages() {
        let (store, account) = sample();
        let inbox = store.folder_with(account, Role::Inbox).unwrap().id;
        add(&store, inbox, 1, "a@x", "", "Hi");
        store.save_folders(account, &[("Work".into(), "Work".into(), None)]).unwrap();
        assert!(list(&store, &Search::default()).is_empty());
        store.remove_account(account).unwrap();
        assert!(store.folders(account).is_empty());
    }
}
