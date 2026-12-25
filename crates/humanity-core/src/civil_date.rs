//! Calendar dates from day counts: the civil (proleptic Gregorian) date of a count of days
//! since 1970-01-01, by Howard Hinnant's days-from-civil algorithm.
//!
//! WHY IT LIVES IN THE CORE (the crate split's rung 0, 2026-10-31,
//! docs/design/crate-split.md): it was the relay's (`relay::epoch_days_to_ymd`), and the app's
//! household page (net::household, "10 November 2026") reached into the server for it. Std
//! only. Several pages still carry their own copy of the same arithmetic; this is the one the
//! relay, the household page and the world's own calendar (`humanity_systems::time`) share.

/// Convert epoch days (since 1970-01-01) to (year, month, day).
pub fn epoch_days_to_ymd(days: i64) -> (i64, u32, u32) {
    // Algorithm from http://howardhinnant.github.io/date_algorithms.html
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}

/// The day number (days since 1970-01-01) of a date: the way back from [`epoch_days_to_ymd`], by the
/// same author's days-from-civil algorithm.
pub fn ymd_to_epoch_days(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (i64::from(m) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// A day number as a file holds it, "2026-12-24", so a person can read and change it in a text editor.
pub fn day_text(day: i64) -> String {
    let (y, m, d) = epoch_days_to_ymd(day);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The day number of "2026-12-24", or None when the text is not a date in that form, or no such day
/// exists (30 February).
pub fn day_of_text(text: &str) -> Option<i64> {
    let mut parts = text.trim().splitn(3, '-');
    let mut next = |len: usize| parts.next().filter(|p| p.len() == len && p.bytes().all(|b| b.is_ascii_digit()));
    let (y, m, d) = (next(4)?.parse().ok()?, next(2)?.parse().ok()?, next(2)?.parse().ok()?);
    let day = ymd_to_epoch_days(y, m, d);
    // A day that comes back as another date was never one: 30 February is 2 March.
    ((1..=12).contains(&m) && epoch_days_to_ymd(day) == (y, m, d)).then_some(day)
}

/// A day in words, "December 24", in the person's language (calendar.date_short).
pub fn day_words(day: i64) -> String {
    let (_, m, d) = epoch_days_to_ymd(day);
    crate::words::tf("calendar.date_short", &[("month", &crate::words::t_dyn(&format!("calendar.month_{m}"))), ("day", &d)])
}

/// Today's date where this computer is: `offset_s` is how far its clock stands from UTC, seconds
/// (east positive).
pub fn today(offset_s: i64) -> i64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    (now + offset_s).div_euclid(86_400)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every day over eight centuries goes there and back, as numbers and as text.
    #[test]
    fn a_day_comes_back_as_itself() {
        for day in (-140_000..=150_000).step_by(17) {
            let (y, m, d) = epoch_days_to_ymd(day);
            assert_eq!(ymd_to_epoch_days(y, m, d), day, "{y}-{m}-{d}");
            assert_eq!(day_of_text(&day_text(day)), Some(day), "{}", day_text(day));
        }
        assert_eq!(day_of_text("1970-01-01"), Some(0));
        assert_eq!(day_of_text("2026-12-24"), Some(20_811));
    }

    /// What is not a date is not read as one.
    #[test]
    fn what_is_no_date_is_refused() {
        for bad in ["", "24-12-2026", "2026-13-01", "2026-00-10", "2026-02-30", "2027-02-29", "2026-1-5", "2026-12-24T10:00", "tomorrow", "2026-12"] {
            assert_eq!(day_of_text(bad), None, "{bad}");
        }
        assert!(day_of_text("2028-02-29").is_some(), "a leap day is a day");
    }
}
