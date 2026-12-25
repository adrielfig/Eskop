//! Signing in on the page of Google or Microsoft, so that the app never sees the password.

use crate::account::{Account, Auth};
use crate::config::Config;
use crate::i18n::{Language, with};
use crate::shell;
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

const WAIT_FOR_PERSON: Duration = Duration::from_secs(300);

struct Provider {
    name: &'static str,
    sign_in: &'static str,
    token: &'static str,
    scope: &'static str,
    /// The address of this PC that the provider accepts to come back to.
    back_to: &'static str,
}

static GOOGLE: Provider = Provider {
    name: "Google",
    sign_in: "https://accounts.google.com/o/oauth2/v2/auth?access_type=offline&prompt=consent",
    token: "https://oauth2.googleapis.com/token",
    scope: "https://mail.google.com/",
    back_to: "http://127.0.0.1",
};

static MICROSOFT: Provider = Provider {
    name: "Microsoft",
    sign_in: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize?prompt=select_account",
    token: "https://login.microsoftonline.com/common/oauth2/v2.0/token",
    scope: "offline_access https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send",
    back_to: "http://localhost",
};

#[derive(Deserialize)]
struct Answer {
    access_token: Option<String>,
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: u64,
    error: Option<String>,
    error_description: Option<String>,
}

/// Permissions that are still valid, by address. They last about an hour.
static TOKENS: LazyLock<Mutex<HashMap<String, (String, Instant)>>> = LazyLock::new(Mutex::default);

fn provider(auth: Auth) -> &'static Provider {
    if auth == Auth::Microsoft { &MICROSOFT } else { &GOOGLE }
}

fn client(auth: Auth, config: &Config) -> (&str, &str) {
    match auth {
        Auth::Microsoft => (&config.microsoft_client_id, ""),
        _ => (&config.google_client_id, &config.google_client_secret),
    }
}

/// Whether this copy of the app is registered with the provider.
pub fn is_ready(auth: Auth, config: &Config) -> bool {
    !client(auth, config).0.is_empty()
}

pub fn tls() -> ureq::tls::TlsConfig {
    ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build()
}

/// Opens the browser, waits for the person, and returns the lasting permission.
pub fn sign_in(email: &str, auth: Auth, config: &Config, l: &Language) -> Result<String, String> {
    let provider = provider(auth);
    if !is_ready(auth, config) {
        return Err(with(l.needs_registration, provider.name));
    }
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let back_to = format!("{}:{port}", provider.back_to);
    let verifier = BASE64_URL_SAFE_NO_PAD.encode(shell::random::<32>());
    let challenge = BASE64_URL_SAFE_NO_PAD.encode(shell::sha256(verifier.as_bytes()));
    let state = BASE64_URL_SAFE_NO_PAD.encode(shell::random::<16>());
    shell::open(&format!(
        "{}&response_type=code&client_id={}&redirect_uri={}&scope={}&state={state}\
         &code_challenge={challenge}&code_challenge_method=S256&login_hint={}",
        provider.sign_in,
        encode(client(auth, config).0),
        encode(&back_to),
        encode(provider.scope),
        encode(email),
    ));

    let code = wait_for_code(&listener, &state, l)?;
    let form = [
        ("grant_type", "authorization_code"),
        ("code", &code),
        ("redirect_uri", &back_to),
        ("code_verifier", &verifier),
    ];
    let answer = ask(auth, config, &form)?;
    remember(email, &answer);
    answer.refresh_token.ok_or_else(|| with(l.sign_in_failed, provider.name))
}

/// A permission for now, from the lasting one. Also returns the new lasting one, if it changed.
pub fn access(
    account: &Account,
    refresh_token: &str,
    config: &Config,
) -> Result<(String, Option<String>), String> {
    if let Some((token, until)) = TOKENS.lock().unwrap().get(&account.email)
        && *until > Instant::now()
    {
        return Ok((token.clone(), None));
    }
    let form = [("grant_type", "refresh_token"), ("refresh_token", refresh_token)];
    let answer = ask(account.auth, config, &form)?;
    remember(&account.email, &answer);
    Ok((answer.access_token.unwrap_or_default(), answer.refresh_token))
}

pub fn forget(email: &str) {
    TOKENS.lock().unwrap().remove(email);
}

fn remember(email: &str, answer: &Answer) {
    if let Some(token) = &answer.access_token {
        let until = Instant::now() + Duration::from_secs(answer.expires_in.saturating_sub(120));
        TOKENS.lock().unwrap().insert(email.into(), (token.clone(), until));
    }
}

fn ask(auth: Auth, config: &Config, form: &[(&str, &str)]) -> Result<Answer, String> {
    let (id, secret) = client(auth, config);
    let mut form = form.to_vec();
    form.push(("client_id", id));
    if !secret.is_empty() {
        form.push(("client_secret", secret));
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(30)))
        .tls_config(tls())
        .build()
        .into();
    let mut response =
        agent.post(provider(auth).token).send_form(form).map_err(|e| e.to_string())?;
    let answer: Answer = response.body_mut().read_json().map_err(|e| e.to_string())?;
    match (&answer.access_token, &answer.error_description, &answer.error) {
        (Some(_), ..) => Ok(answer),
        (_, Some(e), _) | (_, _, Some(e)) => Err(e.clone()),
        _ => Err(response.status().to_string()),
    }
}

fn wait_for_code(listener: &TcpListener, state: &str, l: &Language) -> Result<String, String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let until = Instant::now() + WAIT_FOR_PERSON;
    while Instant::now() < until {
        match listener.accept() {
            // The browser also asks for other things, such as the icon of the page.
            Ok((stream, _)) => {
                if let Some(answer) = read_code(stream, state, l) {
                    return answer;
                }
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    Err(l.sign_in_timeout.into())
}

fn read_code(mut stream: TcpStream, state: &str, l: &Language) -> Option<Result<String, String>> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).ok()?;
    let answer = code_in(&line, state);
    let text = if matches!(answer, Some(Ok(_))) { l.sign_in_done } else { l.sign_in_not_done };
    let page = format!(
        "<!DOCTYPE html><meta charset=\"utf-8\"><title>Eskop</title>\
         <body style=\"font: 20px 'Segoe UI', sans-serif; text-align: center; margin-top: 20vh\">{text}"
    );
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{page}",
        page.len()
    );
    answer
}

/// The code in the first line of a request, such as "GET /?code=...&state=... HTTP/1.1".
fn code_in(line: &str, state: &str) -> Option<Result<String, String>> {
    let (_, query) = line.split_whitespace().nth(1)?.split_once('?')?;
    let value = |key: &str| {
        let pair = query.split('&').filter_map(|pair| pair.split_once('='));
        pair.into_iter().find(|(k, _)| *k == key).map(|(_, value)| decode(value))
    };
    // Without the same state, the answer is not for this request.
    if value("state")? != state {
        return None;
    }
    match value("code") {
        Some(code) => Some(Ok(code)),
        None => Some(Err(value("error_description").or(value("error"))?)),
    }
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let hex = text.get(at + 1..at + 3).and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match (bytes[at], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 2;
            }
            (b'+', _) => out.push(b' '),
            (byte, _) => out.push(byte),
        }
        at += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_comes_only_with_the_right_state() {
        let line = "GET /?state=s1&code=4%2F0Ab+c HTTP/1.1";
        assert_eq!(code_in(line, "s1"), Some(Ok("4/0Ab c".into())));
        assert_eq!(code_in(line, "s2"), None);
        assert_eq!(code_in("GET /favicon.ico HTTP/1.1", "s1"), None);
        let refused = "GET /?error=access_denied&state=s1 HTTP/1.1";
        assert_eq!(code_in(refused, "s1"), Some(Err("access_denied".into())));
    }

    #[test]
    fn values_survive_the_address_bar() {
        let text = "a b&c=d/é%";
        assert_eq!(decode(&encode(text)), text);
    }
}
