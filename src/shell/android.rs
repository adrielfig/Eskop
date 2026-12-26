//! What comes from Android, which only talks Java. The other side is in `packaging/android/java`.

mod crypto;
mod dates;
mod dns;

use crate::config::Config;
use crate::shared::Shared;
use crate::theme::Theme;
use crate::{Start, page, with_app};
pub use crypto::{random, sha256};
pub use dates::Date;
use icu_normalizer::DecomposingNormalizer;
use jni::objects::{GlobalRef, JByteArray, JClass, JObject, JObjectArray, JString, JValue};
use jni::sys::jbyteArray;
use jni::{JNIEnv, JavaVM};
use std::cell::{Cell, RefCell};
use std::error::Error;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

/// `Eskop.java`, where everything that is asked for is.
static JAVA: OnceLock<(JavaVM, GlobalRef)> = OnceLock::new();
static KEEPS_CONNECTED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// The last command of the page, and the one that waits for an answer of the person.
    static LAST: RefCell<String> = const { RefCell::new(String::new()) };
    static WAITING: RefCell<String> = const { RefCell::new(String::new()) };
    static HAS_AGREED: Cell<bool> = const { Cell::new(false) };
}

/// Calls Java from any thread. None if something went wrong there.
fn java<T>(f: impl FnOnce(&mut JNIEnv, &JClass) -> jni::errors::Result<T>) -> Option<T> {
    let (vm, class) = JAVA.get()?;
    let mut env = vm.attach_current_thread_permanently().ok()?;
    let answer = env.with_local_frame(16, |env| f(env, class.as_obj().into()));
    if answer.is_err() {
        let _ = env.exception_clear();
    }
    answer.ok()
}

fn tell(method: &str, texts: &[&str]) {
    java(|env, class| {
        let texts = texts.iter().map(|text| env.new_string(text));
        let texts = texts.collect::<Result<Vec<_>, _>>()?;
        let values: Vec<JValue> = texts.iter().map(|text| JValue::Object(text)).collect();
        let kinds = "Ljava/lang/String;".repeat(values.len());
        env.call_static_method(class, method, format!("({kinds})V"), &values)?;
        Ok(())
    });
}

fn ask_if(method: &str) -> bool {
    java(|env, class| env.call_static_method(class, method, "()Z", &[])?.z()).unwrap_or(false)
}

fn ask_text(method: &str, texts: &[&str]) -> Option<String> {
    java(|env, class| {
        let texts = texts.iter().map(|text| env.new_string(text));
        let texts = texts.collect::<Result<Vec<_>, _>>()?;
        let values: Vec<JValue> = texts.iter().map(|text| JValue::Object(text)).collect();
        let kinds = "Ljava/lang/String;".repeat(values.len());
        let signature = format!("({kinds})Ljava/lang/String;");
        let answer = env.call_static_method(class, method, signature, &values)?.l()?;
        Ok((!answer.is_null()).then(|| env.get_string(&answer.into()).map(String::from)))
    })?
    .transpose()
    .ok()?
}

fn ask_bytes(method: &str, given: &[u8]) -> Option<Vec<u8>> {
    java(|env, class| {
        let given = env.byte_array_from_slice(given)?;
        let answer = env.call_static_method(class, method, "([B)[B", &[(&given).into()])?.l()?;
        Ok((!answer.is_null()).then(|| env.convert_byte_array(JByteArray::from(answer))))
    })?
    .transpose()
    .ok()?
}

// Called by Java, always in the main thread

#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_start(
    mut env: JNIEnv,
    class: JClass,
    folder: JString,
) {
    let (Ok(vm), Ok(class)) = (env.get_java_vm(), env.new_global_ref(class)) else {
        return;
    };
    let _ = JAVA.set((vm, class));
    let folder = PathBuf::from(text(&mut env, &folder));
    let start = Start {
        exe: PathBuf::new(),
        config: Config::load(&folder.join("eskop.ini")),
        folder,
        uses_own_folder: false,
        is_hidden: true,
        is_logging: cfg!(debug_assertions),
    };
    if let Err(e) = crate::open(start, Window, Tray) {
        show_error(&e.to_string());
    }
    with_app(|app| keep_connected(&app.shared));
}

#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_openPage(_: JNIEnv, _: JClass) {
    crate::show_window();
    with_app(|app| keep_connected(&app.shared));
}

#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_closePage(_: JNIEnv, _: JClass) {
    with_app(|app| app.is_writing = false);
    crate::put_page_away();
}

#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_catchUp(_: JNIEnv, _: JClass) {
    crate::catch_up();
}

#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_refresh(_: JNIEnv, _: JClass) {
    with_app(|app| app.run_command(crate::Command::Refresh));
}

#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_restyle(_: JNIEnv, _: JClass) {
    with_app(|app| app.restyle());
}

#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_receive(
    mut env: JNIEnv,
    _: JClass,
    command: JString,
) {
    let command = text(&mut env, &command);
    LAST.set(command.clone());
    run(&command);
}

/// The person said yes, so what asked is done again.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_agree(_: JNIEnv, _: JClass) {
    HAS_AGREED.set(true);
    run(&WAITING.take());
}

#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_addFiles(
    mut env: JNIEnv,
    _: JClass,
    paths: JObjectArray,
) {
    let count = env.get_array_length(&paths).unwrap_or(0);
    let paths = (0..count).filter_map(|at| env.get_object_array_element(&paths, at).ok());
    let paths: Vec<JString> = paths.map(JString::from).collect();
    let paths = paths.iter().map(|path| text(&mut env, path).into()).collect();
    with_app(|app| app.add_files(paths));
}

#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_useBackground(
    mut env: JNIEnv,
    _: JClass,
    path: JString,
) {
    let path = PathBuf::from(text(&mut env, &path));
    with_app(|app| app.set_background(Some(&path)));
}

/// Fills in the type and the rules, and returns the contents, or null if there is no such thing.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_adrielfig_eskop_Eskop_respond(
    mut env: JNIEnv,
    _: JClass,
    path: JString,
    query: JString,
    headers: JObjectArray,
) -> jbyteArray {
    let (path, query) = (text(&mut env, &path), text(&mut env, &query));
    let response = with_app(|app| page::respond(&path, &query, &app.shared, &app.view, true));
    let Some(Some((kind, rules, contents))) = response else {
        return std::ptr::null_mut();
    };
    for (at, header) in [kind, rules].into_iter().enumerate() {
        if let Ok(header) = env.new_string(header) {
            let _ = env.set_object_array_element(&headers, at as i32, header);
        }
    }
    env.byte_array_from_slice(&contents).map_or(std::ptr::null_mut(), |bytes| bytes.into_raw())
}

fn text(env: &mut JNIEnv, text: &JString) -> String {
    env.get_string(text).map(String::from).unwrap_or_default()
}

fn run(command: &str) {
    if let Some(shared) = with_app(|app| app.shared.clone()) {
        crate::receive(command, &shared);
    }
}

pub fn show_error(text: &str) {
    tell("say", &[text]);
}

/// The screen of the phone. Android puts it away, and brings it back, by itself.
#[derive(Clone)]
pub struct Window;

impl Window {
    pub fn show(&self) {}
    pub fn minimize(&self) {}
    pub fn maximize(&self) {}
    pub fn restore(&self) {}
    pub fn close(&self) {}
    pub fn drag(&self) {}
    pub fn resize_from_top(&self) {}
    pub fn quit(&self) {}

    /// What the other threads use to call the window.
    pub fn waker(&self) -> impl Fn() + Send + Sync + use<> {
        || tell("wake", &[])
    }

    pub fn is_in_front(&self) -> bool {
        ask_if("isInFront")
    }

    pub fn follow_theme(&self, theme: &Theme) {
        java(|env, class| {
            let values = [JValue::Int(theme.surface as i32), JValue::Bool(theme.is_dark.into())];
            env.call_static_method(class, "paint", "(IZ)V", &values)?;
            Ok(())
        });
    }

    /// Android does not wait for an answer: this says no, and `agree` runs the command again.
    pub fn confirm(&self, question: &str) -> bool {
        if HAS_AGREED.take() {
            return true;
        }
        WAITING.set(LAST.with_borrow(String::clone));
        tell("ask", &[question]);
        false
    }

    /// What is picked arrives later, in `addFiles`.
    pub fn pick_files(&self) -> Vec<PathBuf> {
        tell("pickFiles", &[]);
        Vec::new()
    }

    /// What is picked arrives later, in `useBackground`.
    pub fn pick_image(&self) -> Option<PathBuf> {
        tell("pickImage", &[]);
        None
    }

    /// A name that is still free among the downloads of the phone.
    pub fn pick_place_to_save(&self, name: &str) -> Option<PathBuf> {
        let folder = PathBuf::from(ask_text("downloads", &[])?);
        let name = Path::new(name).file_name()?;
        let (stem, kind) = (Path::new(name).file_stem()?, Path::new(name).extension());
        (0..1000).find_map(|copy| {
            let mut name = stem.to_os_string();
            if copy > 0 {
                name.push(format!(" ({copy})"));
            }
            if let Some(kind) = kind {
                name.push(".");
                name.push(kind);
            }
            let path = folder.join(name);
            (!path.exists()).then_some(path)
        })
    }
}

/// The phone has notifications, but no tray.
pub struct Tray;

impl Tray {
    pub fn show(&mut self, _unread: bool, _tip: &str, _choices: [&'static str; 3]) {}

    /// `account` is the address that received it, or empty.
    pub fn balloon(&self, title: &str, text: &str, account: &str) {
        tell("announce", &[title, text, account]);
    }
}

pub struct Page;

pub fn make_page(_: &Window, _: Arc<Shared>, _: &Path) -> Result<Page, String> {
    tell("load", &["https://eskop.localhost/"]);
    Ok(Page)
}

impl Page {
    pub fn evaluate_script(&self, script: &str) -> Result<(), String> {
        tell("run", &[script]);
        Ok(())
    }

    pub fn zoom(&self, scale: f64) -> Result<(), String> {
        java(|env, class| {
            let percent = JValue::Int((scale * 100.0) as i32);
            env.call_static_method(class, "zoom", "(I)V", &[percent])?;
            Ok(())
        });
        Ok(())
    }

    pub fn focus(&self) {}
}

pub fn is_dark() -> bool {
    ask_if("isDark")
}

/// The ones that every phone has.
pub fn fonts() -> Vec<String> {
    ["sans-serif", "sans-serif-condensed", "serif", "monospace", "casual", "cursive"]
        .map(String::from)
        .into()
}

/// Opens a page in the browser.
pub fn open(address: &str) {
    tell("open", &[address]);
}

pub fn mark_as_downloaded(_: &Path) {}

/// The language of the phone, such as "pt-BR".
pub fn language() -> String {
    ask_text("language", &[]).unwrap_or_default()
}

/// Separates the accents from the letters.
pub fn decompose(text: &str) -> String {
    DecomposingNormalizer::new_nfd().normalize(text).into()
}

/// The type of the files with this extension.
pub fn content_type(extension: &str) -> String {
    ask_text("typeOf", &[extension]).unwrap_or("application/octet-stream".into())
}

/// Only this app, on this phone, can decrypt it.
pub fn encrypt(text: &str) -> Result<Vec<u8>, String> {
    ask_bytes("encrypt", text.as_bytes()).ok_or("the password could not be protected".into())
}

pub fn decrypt(secret: &[u8]) -> Result<String, Box<dyn Error>> {
    let text = ask_bytes("decrypt", secret).ok_or("the password could not be read")?;
    Ok(String::from_utf8(text)?)
}

/// The server that receives the mail of a domain.
pub fn mail_server(domain: &str) -> Option<String> {
    let answer = java(|env, class| {
        let domain = env.new_string(domain)?;
        let signature = "(Ljava/lang/String;)[B";
        let answer: JObject =
            env.call_static_method(class, "askMailServer", signature, &[(&domain).into()])?.l()?;
        Ok((!answer.is_null()).then(|| env.convert_byte_array(JByteArray::from(answer))))
    })?;
    dns::first_mail_server(&answer?.ok()?)
}

/// Starts or stops the service that keeps the app running, as the person chose.
pub fn keep_connected(shared: &Shared) {
    let is_on = shared.config().keep_connected;
    KEEPS_CONNECTED.store(is_on, Ordering::Relaxed);
    tell("keepConnected", &[if is_on { shared.texts().connected } else { "" }]);
}

pub fn ask_to_run_always() {
    tell("askToRunAlways", &[]);
}

/// Networks forget a connection that is silent, without telling who waits on it.
pub fn keep_alive(socket: &TcpStream) {
    if KEEPS_CONNECTED.load(Ordering::Relaxed) {
        let signs = socket2::TcpKeepalive::new()
            .with_time(Duration::from_secs(20))
            .with_interval(Duration::from_secs(5))
            .with_retries(3);
        let _ = socket2::SockRef::from(socket).set_tcp_keepalive(&signs);
    }
}

/// Android decides when the app runs.
pub fn starts_with_computer() -> bool {
    false
}

pub fn set_start_with_computer(_on: bool, _exe: &Path) -> bool {
    true
}
