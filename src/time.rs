//! The few forms of dates that the protocol has.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DAY: u64 = 86_400;
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Days from 1970-01-01 to a day of the Gregorian calendar, from 1970 on.
fn days(year: u64, month: u64, day: u64) -> Option<u64> {
    // Counted from March, a leap day is the last day of its year.
    let (y, m) = if month > 2 {
        (year, month - 3)
    } else {
        (year.checked_sub(1)?, month + 9)
    };
    let since_year_0 = y * 365 + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + day;
    since_year_0.checked_sub(719_469)
}

/// `20260102T030405Z`
pub(crate) fn amz_date(at: SystemTime) -> String {
    let seconds = at.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let (today, time) = (seconds / DAY, seconds % DAY);
    let starts = |year, month| days(year, month, 1).is_some_and(|d| d <= today);
    let mut year = 1970 + today / 366;
    while starts(year + 1, 1) {
        year += 1;
    }
    let month = (1..=12).rev().find(|m| starts(year, *m)).unwrap_or(1);
    let day = today - days(year, month, 1).unwrap_or(today) + 1;
    let (hour, minute, second) = (time / 3600, time / 60 % 60, time % 60);
    format!("{year:04}{month:02}{day:02}T{hour:02}{minute:02}{second:02}Z")
}

pub(crate) fn from_unix(seconds: u64) -> Option<SystemTime> {
    UNIX_EPOCH.checked_add(Duration::from_secs(seconds))
}

fn from_parts([year, month, day, hour, minute, second]: [u64; 6]) -> Option<SystemTime> {
    let real = (1970..=9999).contains(&year)
        && (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second <= 60;
    if !real {
        return None;
    }
    from_unix(days(year, month, day)? * DAY + hour * 3600 + minute * 60 + second)
}

/// `Fri, 02 Jan 2026 03:04:05 GMT`
pub(crate) fn from_http(text: &str) -> Option<SystemTime> {
    let parts: Vec<_> = text.split([' ', ':']).collect();
    let [_, day, month, year, hour, minute, second, "GMT"] = parts[..] else {
        return None;
    };
    let month = MONTHS.iter().position(|m| *m == month)? as u64 + 1;
    let number = |text: &str| text.parse().ok();
    from_parts([
        number(year)?,
        month,
        number(day)?,
        number(hour)?,
        number(minute)?,
        number(second)?,
    ])
}

/// `2026-01-02T03:04:05.000Z`; parts of a second are dropped.
pub(crate) fn from_iso(text: &str) -> Option<SystemTime> {
    let mut numbers = text
        .strip_suffix('Z')?
        .split(['-', 'T', ':', '.'])
        .map(str::parse);
    let mut parts = [0; 6];
    for part in &mut parts {
        *part = numbers.next()?.ok()?;
    }
    from_parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        // From `date -u -r SECONDS`.
        for (seconds, amz) in [
            (0, "19700101T000000Z"),
            (951_782_399, "20000228T235959Z"),
            (951_782_400, "20000229T000000Z"),
            (1_767_323_045, "20260102T030405Z"),
            (1_798_761_599, "20261231T235959Z"),
            (4_107_542_400, "21000301T000000Z"),
        ] {
            assert_eq!(amz_date(UNIX_EPOCH + Duration::from_secs(seconds)), amz);
        }
        let at = from_unix(1_767_323_045);
        assert_eq!(from_http("Fri, 02 Jan 2026 03:04:05 GMT"), at);
        assert_eq!(from_iso("2026-01-02T03:04:05.123Z"), at);
        assert_eq!(from_iso("2026-01-02T03:04:05Z"), at);
        for wrong in [
            "",
            "2026-13-02T03:04:05Z",
            "2026-01-02",
            "1969-12-31T00:00:00Z",
            "ü",
            "18446744073709551615-01-01T00:00:00Z",
        ] {
            assert_eq!((from_iso(wrong), from_http(wrong)), (None, None), "{wrong}");
        }
        // Each day follows the one before.
        for day in 0..200_000 {
            let text = amz_date(UNIX_EPOCH + Duration::from_secs(day * DAY));
            let number = |from, to| text[from..to].parse().unwrap();
            assert_eq!(days(number(0, 4), number(4, 6), number(6, 8)), Some(day));
        }
    }
}
