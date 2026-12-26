//! Dates for the systems that do not write them in every language by themselves.

use crate::date::Style;
use crate::i18n::Language;
use chrono::{DateTime, Datelike, Local, Locale};

/// A moment in the time zone of the PC.
pub struct Date(DateTime<Local>);

impl Date {
    pub fn new(unix: i64) -> Self {
        Date(DateTime::from_timestamp(unix, 0).unwrap_or_default().into())
    }

    pub fn year_month_day(&self) -> (i32, u32, u32) {
        (self.0.year(), self.0.month(), self.0.day())
    }

    pub fn day(&self, style: Style, l: &Language) -> String {
        let (locale, without_year, long) = match l.code {
            "de" => (Locale::de_DE, "%-d. %b", "%A, %-d. %B %Y"),
            "es" => (Locale::es_ES, "%-d %b", "%A, %-d de %B de %Y"),
            "fr" => (Locale::fr_FR, "%-d %b", "%A %-d %B %Y"),
            "pt-BR" => (Locale::pt_BR, "%-d de %b", "%A, %-d de %B de %Y"),
            "zh-CN" => (Locale::zh_CN, "%-m月%-d日", "%Y年%-m月%-d日 %A"),
            "ja" => (Locale::ja_JP, "%-m月%-d日", "%Y年%-m月%-d日 %A"),
            "ko" => (Locale::ko_KR, "%-m월 %-d일", "%Y년 %-m월 %-d일 %A"),
            _ => (Locale::en_US, "%b %-d", "%A, %B %-d, %Y"),
        };
        let format = match style {
            Style::WithoutYear => without_year,
            Style::Short => "%x",
            Style::Long => long,
        };
        self.0.format_localized(format, locale).to_string()
    }

    /// With 12 or 24 hours, as in the country of the system.
    pub fn time(&self) -> String {
        let country = super::language().replace('-', "_");
        let locale = Locale::try_from(country.as_str()).unwrap_or(Locale::POSIX);
        let one_pm = DateTime::from_timestamp(13 * 3600, 0).unwrap_or_default();
        let has_24_hours = one_pm.format_localized("%X", locale).to_string().contains("13");
        self.0.format(if has_24_hours { "%H:%M" } else { "%-I:%M %p" }).to_string()
    }
}
