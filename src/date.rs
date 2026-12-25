//! Dates in the time zone of the PC, written as each language writes them.

use crate::i18n::Language;
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::Globalization::*;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use windows::core::{HSTRING, PCWSTR};

pub fn now() -> i64 {
    std::time::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_secs() as i64)
}

/// The time for today, the day for this year, and the whole date before that.
pub fn short(unix: i64, l: &Language) -> String {
    let (date, today) = (local(unix), local(now()));
    if (date.wYear, date.wMonth, date.wDay) == (today.wYear, today.wMonth, today.wDay) {
        time(&date)
    } else if date.wYear == today.wYear {
        day(&date, l, DATE_SHORTDATE, Some(l.day_format))
    } else {
        day(&date, l, DATE_SHORTDATE, None)
    }
}

pub fn long(unix: i64, l: &Language) -> String {
    let date = local(unix);
    format!("{}, {}", day(&date, l, DATE_LONGDATE, None), time(&date))
}

fn local(unix: i64) -> SYSTEMTIME {
    // Windows counts from 1601, in steps of 100 nanoseconds.
    let ticks = ((unix + 11_644_473_600) * 10_000_000) as u64;
    let file_time = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let (mut utc, mut local) = Default::default();
    unsafe {
        let _ = FileTimeToSystemTime(&file_time, &mut utc);
        let _ = SystemTimeToTzSpecificLocalTime(None, &utc, &mut local);
    }
    local
}

fn day(
    date: &SYSTEMTIME,
    l: &Language,
    style: ENUM_DATE_FORMATS_FLAGS,
    format: Option<&str>,
) -> String {
    let locale = HSTRING::from(l.code);
    let format = format.map(HSTRING::from);
    let style = if format.is_some() { ENUM_DATE_FORMATS_FLAGS(0) } else { style };
    let format = format.as_ref().map_or(PCWSTR::null(), |f| PCWSTR(f.as_ptr()));
    let mut text = [0u16; 128];
    let length =
        unsafe { GetDateFormatEx(&locale, style, Some(date), format, Some(&mut text), None) };
    String::from_utf16_lossy(&text[..(length as usize).saturating_sub(1)])
}

/// With 12 or 24 hours, as chosen in Windows.
fn time(date: &SYSTEMTIME) -> String {
    let mut text = [0u16; 64];
    let length =
        unsafe { GetTimeFormatEx(None, TIME_NOSECONDS, Some(date), None, Some(&mut text)) };
    String::from_utf16_lossy(&text[..(length as usize).saturating_sub(1)])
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
