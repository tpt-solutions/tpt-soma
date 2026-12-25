//! Text formatting and parsing for [`DateTime`] and [`NaiveDate`].
//!
//! Output is byte-compatible with the chrono release this crate replaces:
//! RFC 3339 with the fractional part shown to 0, 3, 6 or 9 digits (the
//! shortest that is exact), and a `Z` or `+00:00` suffix. The audit ledger
//! hashes this text, so the format must not change.

use crate::civil;
use crate::datetime::NANOS_PER_SEC;
use crate::{DateTime, NaiveDate};
use std::fmt;

/// Error from parsing a date or time string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(String);

impl ParseError {
    fn new(message: impl Into<String>) -> Self {
        ParseError(message.into())
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid date or time: {}", self.0)
    }
}

impl std::error::Error for ParseError {}

fn write_year(out: &mut String, year: i64) {
    if year < 0 {
        out.push_str(&format!("-{:04}", -year));
    } else {
        out.push_str(&format!("{year:04}"));
    }
}

/// RFC 3339 text for `dt`, ending in `suffix` (`"Z"` or `"+00:00"`).
pub(crate) fn rfc3339(dt: &DateTime, suffix: &str) -> String {
    let nanos = dt.unix_nanos();
    let days = nanos.div_euclid(86_400 * NANOS_PER_SEC);
    let day_nanos = nanos.rem_euclid(86_400 * NANOS_PER_SEC);
    let secs_of_day = day_nanos / NANOS_PER_SEC;
    let sub = day_nanos % NANOS_PER_SEC;
    let (y, mo, d) = civil::civil_from_days(days);
    let (h, mi, s) = (secs_of_day / 3600, secs_of_day / 60 % 60, secs_of_day % 60);

    let mut out = String::with_capacity(35);
    write_year(&mut out, y);
    out.push_str(&format!("-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}"));
    // AutoSi: the shortest of 0, 3, 6 or 9 digits that represents the value exactly.
    if sub != 0 {
        if sub % 1_000_000 == 0 {
            out.push_str(&format!(".{:03}", sub / 1_000_000));
        } else if sub % 1_000 == 0 {
            out.push_str(&format!(".{:06}", sub / 1_000));
        } else {
            out.push_str(&format!(".{sub:09}"));
        }
    }
    out.push_str(suffix);
    out
}

/// Formats `dt` with a strftime-style pattern.
///
/// Supported: `%Y %m %d %H %M %S %F %T %%`. Any other `%x` sequence is copied
/// through unchanged, so a typo shows up in the output rather than panicking.
pub(crate) fn strftime(dt: &DateTime, pattern: &str) -> String {
    let nanos = dt.unix_nanos();
    let days = nanos.div_euclid(86_400 * NANOS_PER_SEC);
    let secs_of_day = nanos.rem_euclid(86_400 * NANOS_PER_SEC) / NANOS_PER_SEC;
    let (y, mo, d) = civil::civil_from_days(days);
    let (h, mi, s) = (secs_of_day / 3600, secs_of_day / 60 % 60, secs_of_day % 60);

    let mut out = String::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('Y') => write_year(&mut out, y),
            Some('m') => out.push_str(&format!("{mo:02}")),
            Some('d') => out.push_str(&format!("{d:02}")),
            Some('H') => out.push_str(&format!("{h:02}")),
            Some('M') => out.push_str(&format!("{mi:02}")),
            Some('S') => out.push_str(&format!("{s:02}")),
            Some('F') => {
                write_year(&mut out, y);
                out.push_str(&format!("-{mo:02}-{d:02}"));
            }
            Some('T') => out.push_str(&format!("{h:02}:{mi:02}:{s:02}")),
            Some('%') => out.push('%'),
            Some(other) => {
                out.push('%');
                out.push(other);
            }
            None => out.push('%'),
        }
    }
    out
}

/// Parses strict RFC 3339 (JSON and API input). Requires a `T` (or `t`)
/// separator and an explicit `Z` or `±HH:MM` offset. Leap seconds (`:60`) are
/// rejected.
pub fn parse_rfc3339(s: &str) -> Result<DateTime, ParseError> {
    parse(s, Flavor::Rfc3339)
}

/// Parses the text form Postgres uses for `timestamptz`, for example
/// `2026-12-26 10:00:00.5+00` or `2026-12-26 10:00:00+05:30`. A missing offset
/// is read as UTC.
pub fn parse_postgres_text(s: &str) -> Result<DateTime, ParseError> {
    parse(s, Flavor::Postgres)
}

/// Parses `YYYY-MM-DD`.
pub fn parse_naive_date(s: &str) -> Result<NaiveDate, ParseError> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return Err(ParseError::new(format!("expected YYYY-MM-DD, got {s:?}")));
    }
    let (y, m, d) = (digits(b, 0, 4), digits(b, 5, 2), digits(b, 8, 2));
    match (y, m, d) {
        (Some(y), Some(m), Some(d)) => NaiveDate::from_ymd_opt(y as i32, m, d)
            .ok_or_else(|| ParseError::new(format!("{s:?} is not a calendar date"))),
        _ => Err(ParseError::new(format!("expected YYYY-MM-DD, got {s:?}"))),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flavor {
    Rfc3339,
    Postgres,
}

fn digits(b: &[u8], at: usize, len: usize) -> Option<u32> {
    let slice = b.get(at..at + len)?;
    let mut value = 0u32;
    for &c in slice {
        if !c.is_ascii_digit() {
            return None;
        }
        value = value * 10 + u32::from(c - b'0');
    }
    Some(value)
}

fn parse(s: &str, flavor: Flavor) -> Result<DateTime, ParseError> {
    let err = || ParseError::new(format!("{s:?}"));
    let b = s.as_bytes();

    // YYYY-MM-DD
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return Err(err());
    }
    let year = digits(b, 0, 4).ok_or_else(err)? as i64;
    let month = digits(b, 5, 2).ok_or_else(err)?;
    let day = digits(b, 8, 2).ok_or_else(err)?;
    let date = NaiveDate::from_ymd_opt(year as i32, month, day).ok_or_else(err)?;
    let mut pos = 10;

    // Separator and HH:MM:SS
    match b.get(pos) {
        Some(b'T') | Some(b't') => pos += 1,
        Some(b' ') if flavor == Flavor::Postgres => pos += 1,
        _ => return Err(err()),
    }
    let hour = digits(b, pos, 2).ok_or_else(err)?;
    if b.get(pos + 2) != Some(&b':') {
        return Err(err());
    }
    let minute = digits(b, pos + 3, 2).ok_or_else(err)?;
    if b.get(pos + 5) != Some(&b':') {
        return Err(err());
    }
    let second = digits(b, pos + 6, 2).ok_or_else(err)?;
    pos += 8;
    if hour > 23 || minute > 59 || second > 59 {
        return Err(err());
    }

    // Optional fraction: keep up to nine digits, pad the rest with zeros.
    let mut nanos_of_sec: i64 = 0;
    if b.get(pos) == Some(&b'.') {
        pos += 1;
        let start = pos;
        while pos < b.len() && b[pos].is_ascii_digit() {
            pos += 1;
        }
        if pos == start {
            return Err(err());
        }
        for i in 0..9 {
            let digit = b
                .get(start + i)
                .filter(|_| start + i < pos)
                .map_or(0, |c| c - b'0');
            nanos_of_sec = nanos_of_sec * 10 + i64::from(digit);
        }
    }

    // Offset
    let offset_secs: i64 = match b.get(pos) {
        Some(b'Z') | Some(b'z') if pos + 1 == b.len() => {
            pos += 1;
            0
        }
        Some(sign @ (b'+' | b'-')) => {
            let sign = if *sign == b'+' { 1 } else { -1 };
            let oh = digits(b, pos + 1, 2).ok_or_else(err)? as i64;
            pos += 3;
            let mut om = 0i64;
            if b.get(pos) == Some(&b':') {
                om = digits(b, pos + 1, 2).ok_or_else(err)? as i64;
                pos += 3;
            } else if flavor == Flavor::Rfc3339 {
                return Err(err());
            }
            if oh > 23 || om > 59 {
                return Err(err());
            }
            sign * (oh * 3600 + om * 60)
        }
        None if flavor == Flavor::Postgres => 0,
        _ => return Err(err()),
    };
    if pos != b.len() {
        return Err(err());
    }

    let local_secs = date.days_since_epoch() * 86_400
        + i64::from(hour) * 3_600
        + i64::from(minute) * 60
        + i64::from(second);
    let utc_secs = local_secs - offset_secs;
    utc_secs
        .checked_mul(NANOS_PER_SEC)
        .and_then(|n| n.checked_add(nanos_of_sec))
        .and_then(DateTime::from_unix_nanos)
        .ok_or_else(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TimeZone, Utc};

    fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> DateTime {
        Utc.with_ymd_and_hms(y, mo, d, h, mi, s).unwrap()
    }

    /// Expected strings were produced by the chrono 0.4.41 release this
    /// crate replaces.
    #[test]
    fn rfc3339_matches_chrono_output() {
        let base = at(2026, 12, 26, 10, 0, 0);
        assert_eq!(rfc3339(&base, "Z"), "2026-12-26T10:00:00Z");
        assert_eq!(base.to_rfc3339(), "2026-12-26T10:00:00+00:00");
        let micro = base + crate::Duration::microseconds(123_456);
        assert_eq!(rfc3339(&micro, "Z"), "2026-12-26T10:00:00.123456Z");
        let milli = base + crate::Duration::milliseconds(500);
        assert_eq!(rfc3339(&milli, "Z"), "2026-12-26T10:00:00.500Z");
        let nano = base + crate::Duration::nanoseconds(123_456_789);
        assert_eq!(rfc3339(&nano, "Z"), "2026-12-26T10:00:00.123456789Z");
        let pre_epoch = at(1969, 12, 31, 23, 59, 59) + crate::Duration::milliseconds(500);
        assert_eq!(rfc3339(&pre_epoch, "Z"), "1969-12-31T23:59:59.500Z");
        assert_eq!(
            rfc3339(&at(1900, 3, 1, 12, 30, 45), "Z"),
            "1900-03-01T12:30:45Z"
        );
    }

    #[test]
    fn strftime_subset() {
        let t = at(2026, 12, 26, 10, 5, 9);
        assert_eq!(t.format("%Y-%m-%d %H:%M:%S"), "2026-12-26 10:05:09");
        assert_eq!(t.format("%F %T %%"), "2026-12-26 10:05:09 %");
        assert_eq!(t.format("%q"), "%q");
    }

    #[test]
    fn strict_parse_accepts_offsets_and_normalises_to_utc() {
        assert_eq!(
            parse_rfc3339("2026-12-26T10:00:00Z").unwrap(),
            at(2026, 12, 26, 10, 0, 0)
        );
        let offset = parse_rfc3339("2026-12-26T12:00:00.5+02:00").unwrap();
        assert_eq!(
            offset,
            at(2026, 12, 26, 10, 0, 0) + crate::Duration::milliseconds(500)
        );
        assert!(parse_rfc3339("2026-12-26T10:00:00+00:00").is_ok());
    }

    #[test]
    fn strict_parse_rejects_what_chrono_rejected() {
        assert!(parse_rfc3339("2026-12-26 10:00:00Z").is_err());
        assert!(parse_rfc3339("2026-12-26T10:00:00").is_err());
        assert!(parse_rfc3339("2026-02-30T10:00:00Z").is_err());
        assert!(parse_rfc3339("2026-12-26T10:00:60Z").is_err());
        assert!(parse_rfc3339("2026-12-26T10:00:00.Z").is_err());
        assert!(parse_rfc3339("2026-12-26T10:00:00Zjunk").is_err());
    }

    #[test]
    fn postgres_text_forms() {
        assert_eq!(
            parse_postgres_text("2026-12-26 10:00:00+00").unwrap(),
            at(2026, 12, 26, 10, 0, 0)
        );
        assert_eq!(
            parse_postgres_text("2026-12-26 10:00:00.5+05:30").unwrap(),
            at(2026, 12, 26, 4, 30, 0) + crate::Duration::milliseconds(500)
        );
    }

    #[test]
    fn naive_date_parse() {
        assert_eq!(
            parse_naive_date("2026-02-28").unwrap().to_string(),
            "2026-02-28"
        );
        assert!(parse_naive_date("2026-02-29").is_err());
        assert!(parse_naive_date("26-02-28").is_err());
    }
}
