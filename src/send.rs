//! Writes messages and sends them, through SMTP.

use crate::account::{Account, Auth, Security};
use crate::{message, shell};
use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, Mailboxes, Message, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::{Credentials, Mechanism};
use lettre::{SmtpTransport, Transport};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;

/// What is being written in the window.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub account: i64,
    pub to: String,
    pub cc: String,
    pub bcc: String,
    pub subject: String,
    pub html: String,
    pub files: Vec<DraftFile>,
    pub references: Vec<String>,
    /// The message that this one answers, to mark it as answered.
    pub answers: Option<i64>,
    /// The draft that this one replaces.
    pub draft: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DraftFile {
    pub name: String,
    pub source: Source,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Path(String),
    /// A file inside another message: the message and the part.
    Part(i64, usize),
}

/// A file ready to be sent: name, type and contents.
pub type File = (String, String, Vec<u8>);

pub fn read_file(name: &str, path: &str) -> std::io::Result<File> {
    let extension = Path::new(path).extension().unwrap_or_default().to_string_lossy();
    Ok((name.into(), shell::content_type(&extension), std::fs::read(path)?))
}

/// People separated by commas or semicolons. An error is a part that is not an address.
fn people(text: &str) -> Vec<Result<Mailbox, String>> {
    let mut parts = vec![String::new()];
    let mut in_quotes = false;
    for c in text.chars() {
        in_quotes ^= c == '"';
        match c {
            ',' | ';' | '\n' if !in_quotes => parts.push(String::new()),
            _ => parts.last_mut().unwrap().push(c),
        }
    }
    let parts = parts.iter().map(|p| p.trim()).filter(|p| !p.is_empty());
    parts.map(|p| p.parse().map_err(|_| p.to_string())).collect()
}

/// The first text that should be an address and is not.
pub fn wrong_address(draft: &Draft) -> Option<String> {
    let mut all = [&draft.to, &draft.cc, &draft.bcc].into_iter().flat_map(|text| people(text));
    all.find_map(Result::err)
}

pub fn has_recipient(draft: &Draft) -> bool {
    [&draft.to, &draft.cc, &draft.bcc].iter().any(|text| !text.trim().is_empty())
}

/// A draft can still have wrong addresses, which are left out, and keeps the hidden recipients.
pub fn build(
    draft: &Draft,
    account: &Account,
    files: Vec<File>,
    is_draft: bool,
) -> Result<Message, String> {
    let address = account.email.parse().map_err(|_| account.email.clone())?;
    let name = Some(account.name.clone()).filter(|name| !name.is_empty());
    let domain = account.email.rsplit('@').next().unwrap_or_default();
    let id: String = shell::random::<16>().iter().map(|b| format!("{b:02x}")).collect();
    let mut builder = Message::builder()
        .from(Mailbox::new(name, address))
        .subject(draft.subject.trim())
        .message_id(Some(format!("<{id}@{domain}>")))
        .date_now();
    if is_draft {
        builder = builder.keep_bcc();
    }
    let read = |text: &str| -> Result<Mailboxes, String> {
        people(text).into_iter().filter(|person| !is_draft || person.is_ok()).collect()
    };
    for person in read(&draft.to)? {
        builder = builder.to(person);
    }
    for person in read(&draft.cc)? {
        builder = builder.cc(person);
    }
    for person in read(&draft.bcc)? {
        builder = builder.bcc(person);
    }
    if let Some(last) = draft.references.last() {
        let all: Vec<_> = draft.references.iter().map(|id| format!("<{id}>")).collect();
        builder = builder.in_reply_to(format!("<{last}>")).references(all.join(" "));
    }
    if is_draft {
        // A draft has no need of recipients, but the library asks for one place to send it.
        let own = account.email.parse().map_err(|_| account.email.clone())?;
        let envelope = lettre::address::Envelope::new(None, vec![own]);
        builder = builder.envelope(envelope.map_err(|e| e.to_string())?);
    }

    let html = message::clean(&draft.html);
    let body = MultiPart::alternative()
        .singlepart(SinglePart::plain(message::text(&html)))
        .singlepart(SinglePart::html(html));
    let message = if files.is_empty() {
        builder.multipart(body)
    } else {
        let mut all = MultiPart::mixed().multipart(body);
        for (name, kind, contents) in files {
            let kind = ContentType::parse(&kind).unwrap_or(ContentType::TEXT_PLAIN);
            all = all.singlepart(Attachment::new(name).body(contents, kind));
        }
        builder.multipart(all)
    };
    message.map_err(|e| e.to_string())
}

pub fn transport(account: &Account, password: &str) -> Result<SmtpTransport, String> {
    let server = &account.smtp;
    let builder = match server.security {
        Security::Tls => SmtpTransport::relay(&server.host),
        Security::StartTls => SmtpTransport::starttls_relay(&server.host),
        Security::None => Ok(SmtpTransport::builder_dangerous(&server.host)),
    };
    let mechanisms = if account.auth == Auth::Password {
        vec![Mechanism::Plain, Mechanism::Login]
    } else {
        vec![Mechanism::Xoauth2]
    };
    Ok(builder
        .map_err(|e| e.to_string())?
        .port(server.port)
        .credentials(Credentials::new(account.user.clone(), password.into()))
        .authentication(mechanisms)
        .timeout(Some(Duration::from_secs(60)))
        .build())
}

pub fn send(message: &Message, account: &Account, password: &str) -> Result<(), String> {
    transport(account, password)?.send(message).map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::{attachments, original, summary};

    fn draft() -> Draft {
        Draft {
            to: "\"Souza, Ana\" <ana@example.com>; bob@example.com,".into(),
            bcc: "eve@example.com".into(),
            subject: " Olá ".into(),
            html: "<p>Oi <b>Ana</b><script>x</script></p>".into(),
            references: vec!["1@x".into(), "2@x".into()],
            ..Default::default()
        }
    }

    #[test]
    fn what_is_written_can_be_read_back() {
        let files = vec![("conta.pdf".into(), "application/pdf".into(), b"PDF!".to_vec())];
        let message = build(&draft(), &Account::sample(), files, false).unwrap();
        assert_eq!(message.envelope().to().len(), 3);
        let raw = message.formatted();
        let s = summary(&raw, 0);
        assert_eq!((s.subject.as_str(), s.thread.as_str()), ("Olá", "1@x"));
        assert_eq!(s.recipients, "Souza, Ana, bob@example.com");
        assert_eq!((s.preview.as_str(), s.attachments), ("Oi Ana", true));
        assert!(s.message_id.ends_with("@example.com"));
        assert_eq!(attachments(&raw)[0].name, "conta.pdf");
        let text = String::from_utf8_lossy(&raw);
        assert!(!text.contains("eve@") && !text.contains("script"), "{text}");
    }

    #[test]
    fn drafts_can_be_incomplete() {
        let mut draft = Draft { to: "ana@, bob@x.com".into(), ..draft() };
        assert_eq!(wrong_address(&draft).as_deref(), Some("ana@"));
        assert!(build(&draft, &Account::sample(), vec![], false).is_err());
        let raw = build(&draft, &Account::sample(), vec![], true).unwrap().formatted();
        assert_eq!(original(&raw).to[0].1, "bob@x.com");
        assert_eq!(original(&raw).bcc[0].1, "eve@example.com");
        draft.to.clear();
        draft.bcc.clear();
        assert!(!has_recipient(&draft));
        assert!(build(&draft, &Account::sample(), vec![], true).is_ok());
    }
}
