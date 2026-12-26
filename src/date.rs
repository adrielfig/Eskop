//! Dates in the time zone of the PC, written as each language writes them.

use crate::i18n::Language;
use crate::shell::Date;

pub enum Style {
    WithoutYear,
    Short,
    Long,
}

pub fn now() -> i64 {
    std::time::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_secs() as i64)
}

/// The time for today, the day for this year, and the whole date before that.
pub fn short(unix: i64, l: &Language) -> String {
    let date = Date::new(unix);
    let (day, today) = (date.year_month_day(), Date::new(now()).year_month_day());
    if day == today {
        date.time()
    } else if day.0 == today.0 {
        date.day(Style::WithoutYear, l)
    } else {
        date.day(Style::Short, l)
    }
}

pub fn long(unix: i64, l: &Language) -> String {
    let date = Date::new(unix);
    format!("{}, {}", date.day(Style::Long, l), date.time())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{LANGUAGES, language};

    #[test]
    fn dates_follow_the_language() {
        let noon = 1_577_880_000; // 1 January 2020, 12:00 UTC
        assert!(long(noon, language("pt-BR")).contains("janeiro de 2020"));
        assert!(long(noon, language("de")).contains("Januar 2020"));
        for l in LANGUAGES {
            assert!(short(noon, l).contains("20"), "{}", l.code);
            assert!(!short(now() - 1, l).is_empty());
        }
    }
}
