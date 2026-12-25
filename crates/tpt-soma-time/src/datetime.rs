use crate::format::{self, ParseError};
use crate::{Duration, NaiveDate};
use std::fmt;
use std::ops::{Add, AddAssign, Sub, SubAssign};
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const NANOS_PER_SEC: i64 = 1_000_000_000;
const NANOS_PER_DAY: i64 = 86_400 * NANOS_PER_SEC;

/// An instant in UTC, stored as nanoseconds since 1970-01-01T00:00:00Z.
///
/// The range is about 1677-09-21 to 2262-04-11. Values outside it cannot be
/// represented; constructors return `None` there.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    nanos: i64,
}

/// The UTC clock and constructors. Mirrors the parts of chrono's `Utc` the
/// codebase uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Utc;

/// Constructors on a time zone. Only [`Utc`] implements it.
pub trait TimeZone: Sized {
    /// Builds a UTC instant from calendar fields. Returns `None` when the
    /// fields are out of range or the result overflows the representable range.
    fn with_ymd_and_hms(
        &self,
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        min: u32,
        sec: u32,
    ) -> Option<DateTime>;
}

impl TimeZone for Utc {
    fn with_ymd_and_hms(
        &self,
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        min: u32,
        sec: u32,
    ) -> Option<DateTime> {
        if hour > 23 || min > 59 || sec > 59 {
            return None;
        }
        let date = NaiveDate::from_ymd_opt(year, month, day)?;
        let secs = date.days_since_epoch() * 86_400
            + i64::from(hour) * 3_600
            + i64::from(min) * 60
            + i64::from(sec);
        DateTime::from_unix_nanos(secs.checked_mul(NANOS_PER_SEC)?)
    }
}

impl Utc {
    /// The current instant from the system clock.
    pub fn now() -> DateTime {
        let since_epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is before 1970-01-01");
        let nanos = i64::try_from(since_epoch.as_nanos())
            .expect("system clock is beyond the DateTime range");
        DateTime { nanos }
    }
}

impl DateTime {
    pub(crate) fn from_unix_nanos(nanos: i64) -> Option<Self> {
        Some(DateTime { nanos })
    }

    pub(crate) fn unix_nanos(&self) -> i64 {
        self.nanos
    }

    /// Builds an instant from milliseconds since the Unix epoch.
    pub fn from_timestamp_millis(millis: i64) -> Option<Self> {
        millis
            .checked_mul(1_000_000)
            .map(|nanos| DateTime { nanos })
    }

    /// Parses strict RFC 3339 text. The result is always UTC, so any offset in
    /// the input is applied.
    pub fn parse_from_rfc3339(s: &str) -> Result<Self, ParseError> {
        format::parse_rfc3339(s)
    }

    /// Builds an instant from microseconds since the Unix epoch.
    pub fn from_timestamp_micros(micros: i64) -> Option<Self> {
        micros.checked_mul(1_000).map(|nanos| DateTime { nanos })
    }

    /// Whole seconds since the Unix epoch, rounded down.
    pub fn timestamp(&self) -> i64 {
        self.nanos.div_euclid(NANOS_PER_SEC)
    }

    /// Whole milliseconds since the Unix epoch, rounded down.
    pub fn timestamp_millis(&self) -> i64 {
        self.nanos.div_euclid(1_000_000)
    }

    /// Whole microseconds since the Unix epoch, rounded down.
    pub fn timestamp_micros(&self) -> i64 {
        self.nanos.div_euclid(1_000)
    }

    /// The calendar date in UTC.
    pub fn date_naive(&self) -> NaiveDate {
        NaiveDate::from_days_since_epoch(self.nanos.div_euclid(NANOS_PER_DAY))
    }

    pub fn checked_add_signed(self, rhs: Duration) -> Option<Self> {
        self.nanos
            .checked_add(rhs.num_nanoseconds())
            .map(|nanos| DateTime { nanos })
    }

    /// RFC 3339 text with a `+00:00` offset, e.g. `2026-12-26T10:00:00+00:00`.
    pub fn to_rfc3339(&self) -> String {
        format::rfc3339(self, "+00:00")
    }

    /// Formats with a strftime-style pattern. Supported specifiers are listed
    /// in [`crate::format`].
    pub fn format(&self, pattern: &str) -> String {
        format::strftime(self, pattern)
    }
}

impl Add<Duration> for DateTime {
    type Output = DateTime;

    fn add(self, rhs: Duration) -> DateTime {
        self.checked_add_signed(rhs)
            .expect("DateTime + Duration overflowed")
    }
}

impl AddAssign<Duration> for DateTime {
    fn add_assign(&mut self, rhs: Duration) {
        *self = *self + rhs;
    }
}

impl SubAssign<Duration> for DateTime {
    fn sub_assign(&mut self, rhs: Duration) {
        *self = *self - rhs;
    }
}

impl FromStr for DateTime {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, ParseError> {
        format::parse_rfc3339(s)
    }
}

impl Sub<Duration> for DateTime {
    type Output = DateTime;

    fn sub(self, rhs: Duration) -> DateTime {
        self.checked_add_signed(-rhs)
            .expect("DateTime - Duration overflowed")
    }
}

impl Sub<DateTime> for DateTime {
    type Output = Duration;

    fn sub(self, rhs: DateTime) -> Duration {
        let diff = self
            .nanos
            .checked_sub(rhs.nanos)
            .expect("DateTime - DateTime overflowed");
        Duration::nanoseconds(diff)
    }
}

impl fmt::Debug for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&format::rfc3339(self, "Z"))
    }
}

impl fmt::Display for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&format::rfc3339(self, "Z"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> DateTime {
        Utc.with_ymd_and_hms(y, mo, d, h, mi, s).unwrap()
    }

    #[test]
    fn timestamps_round_down_before_the_epoch() {
        let t = at(1969, 12, 31, 23, 59, 59) + Duration::milliseconds(500);
        assert_eq!(t.timestamp(), -1);
        assert_eq!(t.timestamp_millis(), -500);
        assert_eq!(t.timestamp_micros(), -500_000);
        assert_eq!(
            at(2000, 1, 1, 0, 0, 0).timestamp_micros(),
            946_684_800_000_000
        );
    }

    #[test]
    fn micros_round_trip() {
        let t = DateTime::from_timestamp_micros(1_798_279_200_123_456).unwrap();
        assert_eq!(t.timestamp_micros(), 1_798_279_200_123_456);
        assert_eq!(t.date_naive().to_string(), "2026-12-26");
    }

    #[test]
    fn arithmetic() {
        let a = at(2026, 12, 26, 10, 0, 0);
        let b = a + Duration::hours(2);
        assert_eq!(b - a, Duration::hours(2));
        assert_eq!(b - Duration::hours(2), a);
        assert!(a < b);
    }

    #[test]
    fn invalid_calendar_fields_are_none() {
        assert!(Utc.with_ymd_and_hms(2026, 2, 30, 0, 0, 0).is_none());
        assert!(Utc.with_ymd_and_hms(2026, 1, 1, 24, 0, 0).is_none());
        assert!(Utc.with_ymd_and_hms(2026, 1, 1, 0, 60, 0).is_none());
    }
}
