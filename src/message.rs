//! Reads messages: what the list shows, the page with the text, and the files inside.

use crate::date;
use mail_parser::decoders::html::html_to_text;
use mail_parser::{Address, Message, MessageParser, MessagePart, MimeHeaders, PartType};
use std::borrow::Cow;
use windows::Win32::Globalization::{FoldStringW, MAP_COMPOSITE};

const PREVIEW_CHARS: usize = 160;
const SEARCH_CHARS: usize = 8_000;

/// What the list and the search need to know about a message.
pub struct Summary {
    pub message_id: String,
    /// The id of the message that began the conversation.
    pub thread: String,
    pub from_name: String,
    pub from_email: String,
    pub recipients: String,
    pub subject: String,
    pub preview: String,
    pub date: i64,
    pub attachments: bool,
    pub search: String,
}

pub struct Attachment {
    pub part: usize,
    pub name: String,
    pub size: usize,
}

/// What an answer needs from the message it answers.
#[derive(Default)]
pub struct Original {
    pub from: String,
    pub reply_to: Vec<(String, String)>,
    pub to: Vec<(String, String)>,
    pub cc: Vec<(String, String)>,
    pub bcc: Vec<(String, String)>,
    pub subject: String,
    pub message_id: String,
    pub references: Vec<String>,
    pub html: String,
}

fn parse(raw: &[u8]) -> Message<'_> {
    // The library expects every message to have a part, and an empty one has none.
    let empty = || Message { parts: vec![MessagePart::default()], ..Default::default() };
    MessageParser::default().parse(raw).unwrap_or_else(empty)
}

/// `raw` can be only the beginning of the message. `received` is used if it has no date.
pub fn summary(raw: &[u8], received: i64) -> Summary {
    let m = parse(raw);
    let (from_name, from_email) = people(m.from()).into_iter().next().unwrap_or_default();
    let recipients: Vec<_> = [m.to(), m.cc()]
        .into_iter()
        .flat_map(people)
        .map(|(name, email)| if name.is_empty() { email } else { name })
        .collect();
    let text = m
        .text_bodies()
        .find_map(|part| match &part.body {
            PartType::Text(text) => Some(text.to_string()),
            PartType::Html(html) => Some(self::text(html)),
            _ => None,
        })
        .unwrap_or_default();
    let words: Vec<_> = text.split(|c: char| c.is_whitespace() || is_invisible(c)).collect();
    let text = words.into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let date = m.date().map_or(received, |d| d.to_timestamp()).min(date::now());
    let subject = m.subject().unwrap_or_default().trim().to_string();
    // A few messages have no id, and still have to be told apart.
    let made_up = || format!("{date} {from_email} {subject}");
    let message_id = m.message_id().map_or_else(made_up, str::to_string);
    let recipients = recipients.join(", ");
    let searched: String = text.chars().take(SEARCH_CHARS).collect();
    let search = fold(&format!("{from_name} {from_email} {recipients} {subject} {searched}"));
    let is_mixed = m.content_type().is_some_and(|t| t.subtype() == Some("mixed"));
    Summary {
        thread: references(&m).into_iter().next().unwrap_or_else(|| message_id.clone()),
        message_id,
        from_name,
        from_email,
        recipients,
        subject,
        preview: text.chars().take(PREVIEW_CHARS).collect(),
        date,
        attachments: is_mixed && (m.attachment_count() > 0 || m.parts.len() < 3),
        search,
    }
}

/// The messages that this one answers, from the first of the conversation.
fn references(m: &Message) -> Vec<String> {
    let ids = |value: &mail_parser::HeaderValue| match (value.as_text_list(), value.as_text()) {
        (Some(list), _) => list.iter().map(|id| id.to_string()).collect(),
        (_, Some(id)) => vec![id.to_string()],
        _ => Vec::new(),
    };
    let references = ids(m.references());
    if references.is_empty() { ids(m.in_reply_to()) } else { references }
}

fn people(address: Option<&Address>) -> Vec<(String, String)> {
    let people = address.into_iter().flat_map(|a| a.iter());
    people
        .filter_map(|a| {
            let email = a.address()?.trim().to_string();
            Some((a.name().unwrap_or_default().trim().to_string(), email))
        })
        .collect()
}

/// Characters that newsletters use to keep the preview empty.
fn is_invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{34f}' | '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}')
}

/// Lowercase and without accents, so that a search finds every way of writing a word.
pub fn fold(text: &str) -> String {
    let wide: Vec<u16> = text.encode_utf16().collect();
    if wide.is_empty() {
        return String::new();
    }
    let mut folded = vec![0u16; wide.len() * 4];
    let length = unsafe { FoldStringW(MAP_COMPOSITE, &wide, Some(&mut folded)) } as usize;
    let folded = if length == 0 { &wide } else { &folded[..length] };
    String::from_utf16_lossy(folded)
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect::<String>()
        .to_lowercase()
}

/// The files of a message, without the images that are shown in the text.
pub fn attachments(raw: &[u8]) -> Vec<Attachment> {
    let m = parse(raw);
    let html = html(&m);
    m.attachments
        .iter()
        .map(|&part| (part as usize, &m.parts[part as usize]))
        .filter(|(_, p)| !p.content_id().is_some_and(|id| html.contains(&format!("cid:{id}"))))
        .map(|(part, p)| Attachment { part, name: name(p), size: contents(p).len() })
        .collect()
}

/// Name, type and contents of a file inside the message.
pub fn attachment(raw: &[u8], part: usize) -> Option<(String, String, Vec<u8>)> {
    let m = parse(raw);
    let p = m.parts.get(part)?;
    Some((name(p), kind(p), contents(p).to_vec()))
}

fn contents<'a>(part: &'a MessagePart) -> &'a [u8] {
    match &part.body {
        PartType::Message(m) => m.raw_message(),
        _ => part.contents(),
    }
}

/// A name that is safe to use for a file.
fn name(part: &MessagePart) -> String {
    let given = match (&part.body, part.attachment_name()) {
        (_, Some(name)) => name.to_string(),
        (PartType::Message(m), None) => format!("{}.eml", m.subject().unwrap_or("message")),
        _ => "file".into(),
    };
    safe_name(&given)
}

pub fn safe_name(given: &str) -> String {
    let safe: String = given
        .chars()
        .map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c })
        // These can hide the real extension.
        .filter(|c| !is_invisible(*c) && !('\u{202a}'..='\u{202e}').contains(c))
        .collect();
    match safe.trim_matches([' ', '.']) {
        "" => "file".into(),
        safe => safe.into(),
    }
}

fn kind(part: &MessagePart) -> String {
    match (part.content_type(), &part.body) {
        (Some(t), _) => {
            format!("{}/{}", t.ctype(), t.subtype().unwrap_or("octet-stream")).to_lowercase()
        }
        (_, PartType::Message(_)) => "message/rfc822".into(),
        _ => "application/octet-stream".into(),
    }
}

/// The text of the message as HTML, just as it came.
fn html(m: &Message) -> String {
    m.html_bodies()
        .map(|part| match &part.body {
            PartType::Html(html) => html.to_string(),
            PartType::Text(text) => {
                let text = linked(text.trim_end()).replace("\r\n", "\n").replace('\n', "<br>");
                format!("<div class=\"plain\">{text}</div>")
            }
            _ => String::new(),
        })
        .collect()
}

/// Plain text as HTML, with its links ready to click.
fn linked(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = ["https://", "http://"].iter().filter_map(|p| rest.find(p)).min() {
        let (before, link) = rest.split_at(at);
        let end = link.find(|c: char| c.is_whitespace() || "<>\"".contains(c));
        let link =
            link[..end.unwrap_or(link.len())].trim_end_matches(['.', ',', ';', ':', ')', ']']);
        let shown = escape(link);
        out += &format!("{}<a href=\"{shown}\">{shown}</a>", escape(before));
        rest = &rest[at + link.len()..];
    }
    out + &escape(rest)
}

pub fn escape(text: &str) -> Cow<'_, str> {
    if !text.contains(['&', '<', '>', '"']) {
        return text.into();
    }
    let text = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    text.replace('"', "&quot;").into()
}

/// The page for the frame that shows the message. The frame runs no scripts.
pub fn page(raw: &[u8], id: i64, show_images: bool) -> String {
    let m = parse(raw);
    let mut html = html(&m);
    for (at, part) in m.parts.iter().enumerate() {
        if let Some(cid) = part.content_id() {
            html = html.replace(&format!("cid:{cid}"), &format!("/part/{id}/{at}"));
        }
    }
    // Without this, there would be the sign of a broken image in the place of each one.
    let hide = "<style>img[src^='http'], img[src^='//'] { visibility: hidden; }</style>";
    let hide = if show_images { "" } else { hide };
    format!(
        "<!DOCTYPE html><meta charset=\"utf-8\"><link rel=\"stylesheet\" href=\"/message.css\">{hide}{html}"
    )
}

/// Whether the message shows images that are not inside it.
pub fn has_remote_images(raw: &[u8]) -> bool {
    let html = html(&parse(raw)).to_lowercase();
    [
        "src=\"http",
        "src='http",
        "src=http",
        "src=\"//",
        "background=\"http",
        "url(http",
        "url('http",
        "url(\"http",
    ]
    .iter()
    .any(|sign| html.contains(sign))
}

pub fn original(raw: &[u8]) -> Original {
    let m = parse(raw);
    let from = people(m.from());
    let reply_to = people(m.reply_to());
    let mut references = references(&m);
    let message_id = m.message_id().unwrap_or_default().to_string();
    if !message_id.is_empty() {
        references.push(message_id.clone());
    }
    Original {
        from: from.first().map(|(name, email)| person(name, email)).unwrap_or_default(),
        reply_to: if reply_to.is_empty() { from } else { reply_to },
        to: people(m.to()),
        cc: people(m.cc()),
        bcc: people(m.bcc()),
        subject: m.subject().unwrap_or_default().to_string(),
        message_id,
        references,
        html: clean(&html(&m)),
    }
}

/// "Ana Souza <ana@example.com>", with quotes where the name needs them.
pub fn person(name: &str, email: &str) -> String {
    if name.is_empty() || name == email {
        email.into()
    } else if name.contains(['"', ',', ';', '<', '>', '@', '(', ')', ':', '.', '\\', '[', ']']) {
        format!("\"{}\" <{email}>", name.replace(['"', '\\'], ""))
    } else {
        format!("{name} <{email}>")
    }
}

/// Only text, links and formatting: safe to place in the window of the app.
pub fn clean(html: &str) -> String {
    let mut cleaner = ammonia::Builder::default();
    cleaner.add_tags(["font", "u"]).add_tag_attributes("font", ["color", "size"]);
    cleaner.add_generic_attributes(["align"]);
    cleaner.clean(html).to_string().replace("<div>\n</div>", "")
}

/// Tags that begin and end a line.
const BLOCKS: [&str; 18] = [
    "div",
    "p",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "ul",
    "ol",
    "li",
    "table",
    "tr",
    "blockquote",
    "section",
    "article",
    "header",
    "footer",
];

pub fn text(html: &str) -> String {
    // The library puts together what is in different blocks, so each one becomes a line here.
    let mut lines = String::new();
    for (at, piece) in html.split('<').enumerate() {
        let (tag, after) = piece.split_once('>').unwrap_or((piece, ""));
        let name = tag.trim_start_matches('/').split([' ', '\n', '\r', '\t', '/']).next();
        let name = name.unwrap_or_default().to_ascii_lowercase();
        if at == 0 {
            lines += piece;
        } else if BLOCKS.contains(&name.as_str()) {
            let so_far = lines.trim_end();
            if !so_far.is_empty() && !so_far.ends_with("<br>") {
                lines += "<br>";
            }
            match tag {
                "/p" => lines += "<br>",
                "li" => lines += "- ",
                _ => {}
            }
            lines += after;
        } else {
            let space = if name == "td" { " " } else { "" };
            lines += &format!("{space}<{piece}");
        }
    }
    html_to_text(&lines).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIXED: &str = "From: =?utf-8?q?Jo=C3=A3o?= <joao@example.com>\r\n\
        To: Ana <ana@example.com>, bob@example.com\r\n\
        Subject: Fotos\r\n\
        Message-ID: <2@x>\r\n\
        References: <0@x> <1@x>\r\n\
        Date: Fri, 25 Dec 2020 10:00:00 -0300\r\n\
        MIME-Version: 1.0\r\n\
        Content-Type: multipart/mixed; boundary=b\r\n\r\n\
        --b\r\nContent-Type: text/html; charset=utf-8\r\n\r\n\
        <p>Olá&nbsp;<b>Ana</b></p><img src=\"cid:sun\"><script>alert(1)</script>\r\n\
        --b\r\nContent-Type: image/png\r\nContent-ID: <sun>\r\n\r\nPNG\r\n\
        --b\r\nContent-Type: application/pdf; name=\"a.pdf\"\r\n\
        Content-Disposition: attachment; filename=\"../conta:1.pdf\"\r\n\r\nPDF!\r\n\
        --b--\r\n";

    #[test]
    fn the_list_gets_its_summary() {
        let s = summary(MIXED.as_bytes(), 0);
        assert_eq!((s.from_name.as_str(), s.from_email.as_str()), ("João", "joao@example.com"));
        assert_eq!(s.recipients, "Ana, bob@example.com");
        assert_eq!((s.message_id.as_str(), s.thread.as_str()), ("2@x", "0@x"));
        assert_eq!(s.date, 1_608_901_200);
        assert!(s.attachments);
        assert!(s.preview.starts_with("Olá"), "{}", s.preview);
        assert!(s.search.contains("joao") && s.search.contains("ola"));
    }

    #[test]
    fn a_message_cut_short_can_be_read() {
        for end in 0..MIXED.len() {
            if MIXED.is_char_boundary(end) {
                summary(&MIXED.as_bytes()[..end], 7);
            }
        }
        assert_eq!(summary(b"Subject: Hi\r\n\r\n", 7).date, 7);
    }

    #[test]
    fn files_are_listed_with_safe_names() {
        let files = attachments(MIXED.as_bytes());
        assert_eq!(files.len(), 1); // the image is shown in the text
        assert_eq!((files[0].name.as_str(), files[0].size), ("_conta_1.pdf", 4));
        let (_, kind, contents) = attachment(MIXED.as_bytes(), files[0].part).unwrap();
        assert_eq!((kind.as_str(), contents.as_slice()), ("application/pdf", b"PDF!".as_slice()));
        assert!(page(MIXED.as_bytes(), 9, true).contains("src=\"/part/9/2\""));
    }

    #[test]
    fn answers_quote_only_safe_html() {
        let o = original(MIXED.as_bytes());
        assert_eq!(o.from, "João <joao@example.com>");
        assert_eq!(o.references, ["0@x", "1@x", "2@x"]);
        assert!(o.html.contains("<b>Ana</b>") && !o.html.contains("script"), "{}", o.html);
    }

    #[test]
    fn links_in_plain_text_can_be_clicked() {
        assert_eq!(
            linked("a <b> https://x.com/?a=1&b=2. ok"),
            "a &lt;b&gt; <a href=\"https://x.com/?a=1&amp;b=2\">https://x.com/?a=1&amp;b=2</a>. ok"
        );
    }

    #[test]
    fn plain_text_keeps_the_lines_of_the_blocks() {
        let written = "Hi, <b>Ana</b>!<div>Second</div><div><br></div><div>Last &amp; done</div>";
        assert_eq!(text(written), "Hi, Ana!\nSecond\n\nLast & done");
        assert_eq!(text("<p>One</p><ul><li>a</li><li>b</li></ul>"), "One\n\n- a\n- b");
        assert_eq!(text("<table><tr><td>a</td><td>b</td></tr></table>c"), "a b\nc");
    }

    #[test]
    fn answers_keep_the_lines_of_plain_text() {
        let o = original(b"Subject: Hi\r\n\r\nOne\r\n\r\n> Two\r\n");
        assert_eq!(text(&o.html), "One\n\n> Two");
    }

    #[test]
    fn names_are_quoted_when_needed() {
        assert_eq!(person("Souza, Ana", "a@x.com"), "\"Souza, Ana\" <a@x.com>");
        assert_eq!(person("Ana", "a@x.com"), "Ana <a@x.com>");
        assert_eq!(person("", "a@x.com"), "a@x.com");
    }
}
