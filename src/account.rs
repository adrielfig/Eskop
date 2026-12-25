//! Accounts, and how to find the servers of an address.

use crate::shell;
use serde::{Deserialize, Serialize};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Account {
    pub id: i64,
    pub email: String,
    /// The name that others see.
    pub name: String,
    /// The name used to sign in, which is almost always the address.
    pub user: String,
    pub auth: Auth,
    /// A password, or the permission given by Google or Microsoft, encrypted by Windows.
    pub secret: Vec<u8>,
    pub imap: Server,
    pub smtp: Server,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Auth {
    #[default]
    Password,
    Google,
    Microsoft,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Security {
    #[default]
    Tls,
    StartTls,
    None,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Server {
    pub host: String,
    pub port: u16,
    pub security: Security,
}

impl Auth {
    pub fn key(self) -> &'static str {
        match self {
            Auth::Password => "password",
            Auth::Google => "google",
            Auth::Microsoft => "microsoft",
        }
    }

    pub fn from_key(key: &str) -> Self {
        [Auth::Google, Auth::Microsoft].into_iter().find(|a| a.key() == key).unwrap_or_default()
    }
}

impl Security {
    pub const ALL: [Security; 3] = [Security::Tls, Security::StartTls, Security::None];

    pub fn key(self) -> &'static str {
        match self {
            Security::Tls => "tls",
            Security::StartTls => "starttls",
            Security::None => "none",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL.into_iter().find(|s| s.key() == key).unwrap_or_default()
    }
}

impl Server {
    fn new(host: &str, port: u16, security: Security) -> Self {
        Server { host: host.into(), port, security }
    }
}

impl Account {
    /// These services put what is sent in the Sent folder by themselves.
    pub fn keeps_what_is_sent(&self) -> bool {
        ["gmail.com", "office365.com", "outlook.com"].iter().any(|h| self.smtp.host.ends_with(h))
    }

    #[cfg(test)]
    pub fn sample() -> Self {
        Account {
            email: "me@example.com".into(),
            name: "Me".into(),
            user: "me@example.com".into(),
            secret: vec![1, 2, 3],
            imap: Server::new("imap.example.com", 993, Security::Tls),
            smtp: Server::new("smtp.example.com", 587, Security::StartTls),
            ..Default::default()
        }
    }
}

/// What was found about an address. Servers without a host were not found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub user: String,
    /// Google and Microsoft can sign in on their own page.
    pub provider: Option<Auth>,
    pub imap: Server,
    pub smtp: Server,
}

fn google(email: &str) -> Found {
    Found {
        user: email.into(),
        provider: Some(Auth::Google),
        imap: Server::new("imap.gmail.com", 993, Security::Tls),
        smtp: Server::new("smtp.gmail.com", 465, Security::Tls),
    }
}

fn microsoft(email: &str) -> Found {
    Found {
        user: email.into(),
        provider: Some(Auth::Microsoft),
        imap: Server::new("outlook.office365.com", 993, Security::Tls),
        smtp: Server::new("smtp.office365.com", 587, Security::StartTls),
    }
}

/// Finds the servers of an address, from the surest source to a guess. It uses the network.
pub fn find(email: &str) -> Found {
    let domain = email.rsplit('@').next().unwrap_or_default().to_lowercase();
    if let Some(found) = known(email, &domain) {
        return found;
    }
    let mail_server = shell::mail_server(&domain).unwrap_or_default().to_lowercase();
    if mail_server.ends_with(".google.com") || mail_server.ends_with(".googlemail.com") {
        return google(email);
    }
    if mail_server.ends_with(".outlook.com") {
        return microsoft(email);
    }
    // Domains often keep their mail at a hosting company, which the mail server gives away.
    let company = mail_server.split_once('.').map_or("", |(_, company)| company);
    let mut pages = vec![
        format!("https://autoconfig.{domain}/mail/config-v1.1.xml"),
        format!("https://autoconfig.thunderbird.net/v1.1/{domain}"),
    ];
    if company.contains('.') {
        pages.push(format!("https://autoconfig.thunderbird.net/v1.1/{company}"));
    }
    pages.iter().find_map(|page| published(email, &download(page)?)).unwrap_or_else(|| {
        let names = |first: &str| [format!("{first}.{domain}"), format!("mail.{domain}")];
        let guess = |hosts: [String; 2], options: &[(u16, Security)]| {
            let all = hosts.iter().flat_map(|h| options.iter().map(move |&(p, s)| (h, p, s)));
            all.into_iter()
                .find(|(host, port, _)| answers(host, *port))
                .map(|(host, port, security)| Server::new(host, port, security))
                .unwrap_or(Server::new("", options[0].0, options[0].1))
        };
        Found {
            user: email.into(),
            provider: None,
            imap: guess(names("imap"), &[(993, Security::Tls), (143, Security::StartTls)]),
            smtp: guess(names("smtp"), &[(465, Security::Tls), (587, Security::StartTls)]),
        }
    })
}

fn known(email: &str, domain: &str) -> Option<Found> {
    match domain.split('.').next()? {
        "gmail" | "googlemail" => Some(google(email)),
        // Such as outlook.com.br and hotmail.co.uk.
        "outlook" | "hotmail" | "live" | "msn" => Some(microsoft(email)),
        _ => None,
    }
}

fn download(page: &str) -> Option<String> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .tls_config(crate::oauth::tls())
        .build();
    ureq::Agent::new_with_config(config).get(page).call().ok()?.body_mut().read_to_string().ok()
}

/// Reads the settings that a domain publishes for mail apps, in the format of Thunderbird.
fn published(email: &str, xml: &str) -> Option<Found> {
    let server = |kind: &str| {
        let from = xml.find(&format!("type=\"{kind}\""))?;
        let block = &xml[from..];
        let block = &block[..block.find("Server>")?];
        let value = |tag: &str| {
            let (_, rest) = block.split_once(&format!("<{tag}>"))?;
            Some(rest.split_once('<')?.0.trim().to_string())
        };
        let security = match value("socketType")?.as_str() {
            "SSL" => Security::Tls,
            "STARTTLS" => Security::StartTls,
            _ => return None,
        };
        let user = value("username").unwrap_or_default();
        Some((
            Server { host: value("hostname")?, port: value("port")?.parse().ok()?, security },
            user,
        ))
    };
    let ((imap, user), (smtp, _)) = (server("imap")?, server("smtp")?);
    let local_part = email.split('@').next()?;
    let user = match user.as_str() {
        "%EMAILLOCALPART%" => local_part.into(),
        _ => email.into(),
    };
    Some(Found { user, provider: None, imap, smtp })
}

fn answers(host: &str, port: u16) -> bool {
    let addresses = (host, port).to_socket_addrs().into_iter().flatten().take(1);
    addresses.into_iter().any(|a| TcpStream::connect_timeout(&a, Duration::from_secs(3)).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_services_are_known() {
        let provider = |email: &str| known(email, email.split('@').nth(1)?)?.provider;
        assert_eq!(provider("a@gmail.com"), Some(Auth::Google));
        assert_eq!(provider("a@hotmail.co.uk"), Some(Auth::Microsoft));
        assert_eq!(provider("a@outlook.com.br"), Some(Auth::Microsoft));
        assert_eq!(provider("a@example.com"), None);
    }

    #[test]
    fn published_settings_are_read() {
        let xml = r#"<clientConfig><emailProvider id="example.com">
            <incomingServer type="pop3"><hostname>pop.example.com</hostname></incomingServer>
            <incomingServer type="imap"><hostname>in.example.com</hostname><port>993</port>
              <socketType>SSL</socketType><username>%EMAILLOCALPART%</username></incomingServer>
            <outgoingServer type="smtp"><hostname>out.example.com</hostname><port>587</port>
              <socketType>STARTTLS</socketType></outgoingServer>
            </emailProvider></clientConfig>"#;
        let found = published("ana@example.com", xml).unwrap();
        assert_eq!(found.user, "ana");
        assert_eq!(found.imap, Server::new("in.example.com", 993, Security::Tls));
        assert_eq!(found.smtp, Server::new("out.example.com", 587, Security::StartTls));
        assert_eq!(published("ana@example.com", "<html>Not found</html>"), None);
    }
}
