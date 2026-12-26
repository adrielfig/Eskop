//! What the window and the threads that use the network have in common.

use crate::account::{Account, Auth, Found};
use crate::config::Config;
use crate::i18n::{self, Language};
use crate::store::{Message, Store};
use crate::{oauth, shell};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

/// What the threads tell the window.
pub enum Event {
    /// The store has something new.
    Changed,
    /// Messages that arrived in an inbox: how many, and the sender and subject of the last.
    NewMail {
        account: i64,
        count: usize,
        from: String,
        subject: String,
    },
    /// An account connected, or could not.
    Connection {
        account: i64,
        error: Option<String>,
    },
    /// A folder is in line with the server, or could not be.
    Synced(i64),
    /// The whole message is in the store.
    Downloaded(i64),
    /// Something the person asked for did not work.
    Failed(String),
    /// The servers of an address that is being added.
    Found(Found),
    /// An account was added, or could not be.
    Added(Result<i64, String>),
    /// What was written was sent, or could not be.
    Sent(Result<(), String>),
    DraftSaved(Result<(), String>),
    /// The newer version of the app, if there is one.
    Update(Result<Option<String>, String>),
    /// A newer version was found without being asked for.
    NewVersion {
        version: String,
        is_installed: bool,
    },
}

pub struct Shared {
    pub store: Store,
    pub config: Mutex<Config>,
    /// Where the settings, the messages and the picture are.
    pub folder: PathBuf,
    events: Mutex<Vec<Event>>,
    waker: Box<dyn Fn() + Send + Sync>,
    log: Option<Mutex<File>>,
}

impl Shared {
    pub fn new(
        store: Store,
        config: Config,
        folder: PathBuf,
        waker: Box<dyn Fn() + Send + Sync>,
        log: Option<File>,
    ) -> Self {
        Shared {
            store,
            config: Mutex::new(config),
            folder,
            events: Mutex::default(),
            waker,
            log: log.map(Mutex::new),
        }
    }

    pub fn config(&self) -> Config {
        self.config.lock().unwrap().clone()
    }

    pub fn texts(&self) -> &'static Language {
        i18n::language(&self.config.lock().unwrap().language)
    }

    pub fn send(&self, event: Event) {
        self.events.lock().unwrap().push(event);
        self.wake();
    }

    /// Makes the window look at what was asked for and what the threads told.
    pub fn wake(&self) {
        (self.waker)();
    }

    pub fn take_events(&self) -> Vec<Event> {
        std::mem::take(&mut self.events.lock().unwrap())
    }

    pub fn log(&self, text: &str) {
        if let Some(log) = &self.log {
            let _ = writeln!(log.lock().unwrap(), "{} {text}", crate::date::now());
        }
    }

    /// The messages that open together with this one.
    pub fn opened_with(&self, m: &Message) -> Vec<Message> {
        if self.config.lock().unwrap().conversations {
            self.store.conversation(m)
        } else {
            vec![m.clone()]
        }
    }

    /// The messages behind lines of the list: whole conversations, or only themselves.
    pub fn messages(&self, ids: &[i64]) -> Vec<Message> {
        if self.config.lock().unwrap().conversations {
            self.store.with_conversations(ids)
        } else {
            ids.iter().filter_map(|id| self.store.message(*id)).collect()
        }
    }

    /// The password of an account, or a permission that is valid now.
    pub fn password(&self, account: &Account) -> Result<String, String> {
        let secret = shell::decrypt(&account.secret).map_err(|e| e.to_string())?;
        if account.auth == Auth::Password {
            return Ok(secret);
        }
        let (token, renewed) = oauth::access(account, &secret, &self.config())?;
        if let Some(renewed) = renewed {
            let secret = shell::encrypt(&renewed).map_err(|e| e.to_string())?;
            self.store.save_secret(account.id, &secret).map_err(|e| e.to_string())?;
        }
        Ok(token)
    }
}
