//! Settings, kept in a small text file beside the program.

use crate::store::Order;
use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// A code from `i18n`, or "auto" to follow Windows.
    pub language: String,
    pub notifications: bool,
    /// On phones, a service that Android does not stop.
    pub keep_connected: bool,
    pub auto_update: bool,
    /// Senders can see when and where their images are loaded.
    pub remote_images: bool,
    /// Draws with the graphics card, which takes about 80 MB more.
    pub hardware_acceleration: bool,
    pub signature: String,

    /// A name from `theme::THEMES`, "custom", or "auto" to follow Windows.
    pub theme: String,
    /// Background, surface, text and accent of the custom theme.
    pub colors: [u32; 4],
    /// Empty for the one of the theme.
    pub font: String,
    pub font_size: u32,
    /// The size of the whole window, in percent.
    pub zoom: u32,
    pub row_height: u32,
    /// A picture beside the program, or nothing.
    pub background: String,
    /// How much of the picture the window covers, in percent.
    pub opacity: u32,

    pub order: Order,
    /// Messages of the same conversation make a single line.
    pub conversations: bool,
    pub list_preview: bool,
    pub avatars: bool,
    /// The message opens beside the list, and not in its place.
    pub reading_pane: bool,

    /// They identify the app, not the person, to Google and Microsoft.
    pub google_client_id: String,
    pub google_client_secret: String,
    pub microsoft_client_id: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            language: "auto".into(),
            notifications: true,
            keep_connected: false,
            auto_update: true,
            remote_images: false,
            hardware_acceleration: false,
            signature: String::new(),
            theme: "auto".into(),
            colors: [0x1b1c20, 0x232429, 0xecedef, 0x7aa2f7],
            font: String::new(),
            font_size: 14,
            zoom: 100,
            row_height: 42,
            background: String::new(),
            opacity: 85,
            order: Order::Newest,
            conversations: true,
            list_preview: true,
            avatars: false,
            reading_pane: false,
            google_client_id: option_env!("ESKOP_GOOGLE_CLIENT_ID").unwrap_or("").into(),
            google_client_secret: option_env!("ESKOP_GOOGLE_CLIENT_SECRET").unwrap_or("").into(),
            microsoft_client_id: option_env!("ESKOP_MICROSOFT_CLIENT_ID").unwrap_or("").into(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).map(|text| Self::parse(&text)).unwrap_or_default()
    }

    /// Settings that are missing or make no sense keep their default.
    fn parse(text: &str) -> Self {
        let mut c = Config::default();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "language" => c.language = value.into(),
                "notifications" => c.notifications = value != "0",
                "keep_connected" => c.keep_connected = value == "1",
                "auto_update" => c.auto_update = value != "0",
                "remote_images" => c.remote_images = value == "1",
                "hardware_acceleration" => c.hardware_acceleration = value == "1",
                "signature" => c.signature = unescape(value),
                "theme" => c.theme = value.into(),
                "colors" => {
                    for (color, text) in c.colors.iter_mut().zip(value.split(',')) {
                        *color = parse_color(text).unwrap_or(*color);
                    }
                }
                "font" => c.font = font_name(value),
                "font_size" => c.font_size = value.parse().unwrap_or(c.font_size),
                "zoom" => c.zoom = value.parse().unwrap_or(c.zoom),
                "row_height" => c.row_height = value.parse().unwrap_or(c.row_height),
                "background" => c.background = value.into(),
                "opacity" => c.opacity = value.parse().unwrap_or(c.opacity),
                "order" => c.order = Order::from_key(value),
                "conversations" => c.conversations = value != "0",
                "list_preview" => c.list_preview = value != "0",
                "avatars" => c.avatars = value == "1",
                "reading_pane" => c.reading_pane = value == "1",
                "google_client_id" if !value.is_empty() => c.google_client_id = value.into(),
                "google_client_secret" if !value.is_empty() => {
                    c.google_client_secret = value.into();
                }
                "microsoft_client_id" if !value.is_empty() => c.microsoft_client_id = value.into(),
                _ => {}
            }
        }
        c.within_limits()
    }

    /// Sizes with which the window can still be used.
    pub fn within_limits(mut self) -> Self {
        self.font_size = self.font_size.clamp(10, 32);
        self.zoom = self.zoom.clamp(50, 200);
        self.row_height = self.row_height.clamp(28, 90);
        self.opacity = self.opacity.clamp(20, 100);
        self
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, self.to_text())
    }

    fn to_text(&self) -> String {
        [
            format!("language={}", self.language),
            format!("notifications={}", self.notifications as u8),
            format!("keep_connected={}", self.keep_connected as u8),
            format!("auto_update={}", self.auto_update as u8),
            format!("remote_images={}", self.remote_images as u8),
            format!("hardware_acceleration={}", self.hardware_acceleration as u8),
            format!("signature={}", escape(&self.signature)),
            format!("theme={}", self.theme),
            format!("colors={}", self.colors.map(|color| format!("{color:06x}")).join(",")),
            format!("font={}", self.font),
            format!("font_size={}", self.font_size),
            format!("zoom={}", self.zoom),
            format!("row_height={}", self.row_height),
            format!("background={}", self.background),
            format!("opacity={}", self.opacity),
            format!("order={}", self.order.key()),
            format!("conversations={}", self.conversations as u8),
            format!("list_preview={}", self.list_preview as u8),
            format!("avatars={}", self.avatars as u8),
            format!("reading_pane={}", self.reading_pane as u8),
            format!("google_client_id={}", self.google_client_id),
            format!("google_client_secret={}", self.google_client_secret),
            format!("microsoft_client_id={}", self.microsoft_client_id),
        ]
        .map(|line| line + "\r\n")
        .concat()
    }
}

/// Such as "#1b1c20" or "1b1c20".
pub fn parse_color(text: &str) -> Option<u32> {
    let digits = text.trim().trim_start_matches('#');
    (digits.len() == 6).then(|| u32::from_str_radix(digits, 16).ok()).flatten()
}

/// It goes into the style of the page, where quotes and the like would have a meaning.
pub fn font_name(text: &str) -> String {
    text.trim().chars().filter(|c| c.is_alphanumeric() || " -_.".contains(*c)).collect()
}

/// Keeps a text of several lines in a single one.
fn escape(text: &str) -> String {
    text.trim().replace('\\', r"\\").replace('\r', "").replace('\n', r"\n")
}

fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.clone().next() == Some('n') => {
                chars.next();
                out.push('\n');
            }
            '\\' => out.extend(chars.next()),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_saving_and_loading() {
        let c = Config {
            language: "ja".into(),
            notifications: false,
            keep_connected: true,
            auto_update: false,
            remote_images: true,
            hardware_acceleration: true,
            signature: "Ana = Souza\nC:\\new\\nice".into(),
            theme: "custom".into(),
            colors: [0x000001, 0xffffff, 0x123456, 0xabcdef],
            font: "Yu Gothic UI".into(),
            font_size: 18,
            zoom: 125,
            row_height: 54,
            background: "eskop-1.jpg".into(),
            opacity: 60,
            order: Order::Unread,
            conversations: false,
            list_preview: false,
            avatars: true,
            reading_pane: true,
            google_client_id: "a.apps.googleusercontent.com".into(),
            google_client_secret: "b=c".into(),
            microsoft_client_id: "d".into(),
        };
        assert_eq!(Config::parse(&c.to_text()), c);
        assert_eq!(Config::parse(&Config::default().to_text()), Config::default());
        assert_eq!(Config::parse("font_size=999\nzoom=x\ncolors=zz").font_size, 32);
        assert_eq!(font_name("a\"; } body { x: \\"), "a  body  x ");
    }
}
