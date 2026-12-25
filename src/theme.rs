//! The colors, as 0xRRGGBB, the same as in Cesvy. To add a theme, list it here and name it in
//! `i18n`.

use crate::config::Config;
use crate::shell;

#[derive(Clone, Copy)]
pub struct Theme {
    /// As in the settings file.
    pub name: &'static str,
    pub is_dark: bool,
    pub background: u32,
    /// The top and the side of the window.
    pub surface: u32,
    pub border: u32,
    pub hover: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub font: &'static str,
    pub is_square: bool,
}

pub static THEMES: [Theme; 6] = [
    Theme {
        name: "light",
        is_dark: false,
        background: 0xfbfbfd,
        surface: 0xf0f1f5,
        border: 0xd6d9e0,
        hover: 0xe6eaf3,
        text: 0x1c1f26,
        muted: 0x676d7a,
        accent: 0x3563e9,
        on_accent: 0xffffff,
        font: "Segoe UI",
        is_square: false,
    },
    Theme {
        name: "dark",
        is_dark: true,
        background: 0x1b1c20,
        surface: 0x232429,
        border: 0x383a42,
        hover: 0x2d2f37,
        text: 0xecedef,
        muted: 0x9a9da8,
        accent: 0x7aa2f7,
        on_accent: 0x14151a,
        font: "Segoe UI",
        is_square: false,
    },
    Theme {
        name: "autumn",
        is_dark: true,
        background: 0x271b15,
        surface: 0x33231b,
        border: 0x563a2a,
        hover: 0x422c21,
        text: 0xf6e7d8,
        muted: 0xc2a18a,
        accent: 0xee8a3c,
        on_accent: 0x271b15,
        font: "Segoe UI",
        is_square: false,
    },
    Theme {
        name: "terminal",
        is_dark: true,
        background: 0x090d09,
        surface: 0x0f160f,
        border: 0x234527,
        hover: 0x15251a,
        text: 0x86ef94,
        muted: 0x57a864,
        accent: 0x39ff5a,
        on_accent: 0x090d09,
        font: "Consolas",
        is_square: true,
    },
    Theme {
        name: "midnight",
        is_dark: true,
        background: 0x0f1020,
        surface: 0x16182d,
        border: 0x2d3057,
        hover: 0x20234a,
        text: 0xe4e5fa,
        muted: 0x9396c6,
        accent: 0x9b87ff,
        on_accent: 0x0f1020,
        font: "Segoe UI",
        is_square: false,
    },
    Theme {
        name: "ocean",
        is_dark: true,
        background: 0x0b2230,
        surface: 0x102d3e,
        border: 0x1f4e66,
        hover: 0x173d53,
        text: 0xddf3fa,
        muted: 0x86b6c8,
        accent: 0x2ec4d6,
        on_accent: 0x062029,
        font: "Segoe UI",
        is_square: false,
    },
];

/// None follows Windows.
fn find(c: &Config) -> Option<Theme> {
    if c.theme == CUSTOM {
        return Some(custom(c.colors));
    }
    THEMES.into_iter().find(|theme| theme.name == c.theme)
}

/// The theme in use now.
pub fn current(c: &Config) -> Theme {
    find(c).unwrap_or(THEMES[shell::is_dark() as usize])
}

/// The person chooses four colors, and the others come from them.
pub const CUSTOM: &str = "custom";

fn custom([background, surface, text, accent]: [u32; 4]) -> Theme {
    Theme {
        name: CUSTOM,
        is_dark: brightness(background) < 128,
        background,
        surface,
        border: mix(background, text, 20),
        hover: mix(background, accent, 18),
        text,
        muted: mix(text, background, 35),
        accent,
        on_accent: if brightness(accent) < 128 { 0xffffff } else { 0x14151a },
        ..THEMES[0]
    }
}

fn parts(color: u32) -> [u32; 3] {
    [color >> 16 & 0xff, color >> 8 & 0xff, color & 0xff]
}

/// From 0 to 255, as the eye sees it.
fn brightness(color: u32) -> u32 {
    let [red, green, blue] = parts(color);
    (red * 299 + green * 587 + blue * 114) / 1000
}

fn mix(from: u32, to: u32, percent: u32) -> u32 {
    let (from, to) = (parts(from), parts(to));
    let part = |i| (from[i] * (100 - percent) + to[i] * percent) / 100;
    part(0) << 16 | part(1) << 8 | part(2)
}

/// The part of the style that depends on the settings. The rest is in `style.css`.
pub fn style(c: &Config) -> String {
    let mut style = match find(c) {
        Some(theme) => rules(theme),
        None => format!(
            "{}\n@media (prefers-color-scheme: dark) {{ {} }}",
            rules(THEMES[0]),
            rules(THEMES[1])
        ),
    };
    style += &format!("\n:root {{ font-size: {}px; --row: {}px; }}", c.font_size, c.row_height);
    if !c.font.is_empty() {
        style += &format!("\n:root {{ --font: \"{}\"; }}", c.font);
    }
    if !c.background.is_empty() {
        style += &format!(
            "\n:root {{ --glass: {}%; }}\nbody {{ background: url(\"/background?{}\") center / cover; }}",
            c.opacity, c.background
        );
    }
    style
}

/// Messages have no colors of the theme, because most of them expect white.
pub fn message_style(c: &Config) -> String {
    let font = if c.font.is_empty() { THEMES[0].font } else { &c.font };
    format!("body {{ font: {}px/1.5 \"{font}\", sans-serif; }}", c.font_size)
}

fn rules(t: Theme) -> String {
    let scheme = if t.is_dark { "dark" } else { "light" };
    let corners = if t.is_square {
        ":not(.dot, .avatar, [type=radio]) { border-radius: 3px !important; }"
    } else {
        ""
    };
    format!(
        ":root {{ color-scheme: {scheme}; --paper: #{:06x}; --back: #{:06x}; --line: #{:06x}; \
         --hover: #{:06x}; --text: #{:06x}; --faint: #{:06x}; --main: #{:06x}; \
         --on-main: #{:06x}; --font: \"{}\"; }} {corners}",
        t.background, t.surface, t.border, t.hover, t.text, t.muted, t.accent, t.on_accent, t.font
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_colors_come_from_the_chosen_ones() {
        assert_eq!(mix(0x000000, 0xffffff, 50), 0x7f7f7f);
        let light = custom([0xffffff, 0xeeeeee, 0x000000, 0x003399]);
        assert!(!light.is_dark && light.on_accent == 0xffffff);
        assert!(custom([0x101010, 0x202020, 0xffffff, 0xffee00]).is_dark);
    }
}
