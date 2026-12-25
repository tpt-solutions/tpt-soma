use crate::civil;
use crate::format::{ParseError, parse_naive_date};
use std::fmt;
use std::str::FromStr;

/// A calendar date with no time zone (proleptic Gregorian).
///
/// Stored as a day count from 1970-01-01.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NaiveDate {
    days: i64,
}

/// A number of whole days, for [`NaiveDate::checked_add_days`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Days(u64);

impl Days {
    pub const fn new(days: u64) -> Self {
        Days(days)
    }
}

impl NaiveDate {
    /// Builds a date from year, month (1-12) and day. Returns `None` for an
    /// impossible date such as 2026-02-29.
    pub fn from_ymd_opt(year: i32, month: u32, day: u32) -> Option<Self> {
        let max_day = civil::days_in_month(i64::from(year), month)?;
        if day == 0 || day > max_day {
            return None;
        }
        Some(NaiveDate {
            days: civil::days_from_civil(i64::from(year), month, day),
        })
    }

    pub fn year(&self) -> i32 {
        civil::civil_from_days(self.days).0 as i32
    }

    pub fn month(&self) -> u32 {
        civil::civil_from_days(self.days).1
    }

    pub fn day(&self) -> u32 {
        civil::civil_from_days(self.days).2
    }

    pub fn checked_add_days(self, days: Days) -> Option<Self> {
        let n = i64::try_from(days.0).ok()?;
        self.days.checked_add(n).map(|days| NaiveDate { days })
    }

    pub fn checked_sub_days(self, days: Days) -> Option<Self> {
        let n = i64::try_from(days.0).ok()?;
        self.days.checked_sub(n).map(|days| NaiveDate { days })
    }

    /// Days since 1970-01-01 (negative before it).
    pub(crate) fn days_since_epoch(&self) -> i64 {
        self.days
    }

    pub(crate) fn from_days_since_epoch(days: i64) -> Self {
        NaiveDate { days }
    }
}

impl FromStr for NaiveDate {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, ParseError> {
        parse_naive_date(s)
    }
}

impl fmt::Display for NaiveDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (y, m, d) = civil::civil_from_days(self.days);
        if y < 0 {
            write!(f, "-{:04}-{m:02}-{d:02}", -y)
        } else {
            write!(f, "{y:04}-{m:02}-{d:02}")
        }
    }
}

impl fmt::Debug for NaiveDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_calendar_dates() {
        assert!(NaiveDate::from_ymd_opt(2026, 2, 29).is_none());
        assert!(NaiveDate::from_ymd_opt(2024, 2, 29).is_some());
        assert!(NaiveDate::from_ymd_opt(2026, 0, 1).is_none());
        assert!(NaiveDate::from_ymd_opt(2026, 4, 31).is_none());
    }

    #[test]
    fn adds_days_across_month_and_leap_boundaries() {
        let feb = NaiveDate::from_ymd_opt(2026, 2, 28).unwrap();
        assert_eq!(
            feb.checked_add_days(Days::new(1)).unwrap().to_string(),
            "2026-03-01"
        );
        let leap = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
        assert_eq!(
            leap.checked_add_days(Days::new(366)).unwrap().to_string(),
            "2025-03-01"
        );
    }

    #[test]
    fn accessors_and_display() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
        assert_eq!((d.year(), d.month(), d.day()), (2026, 12, 6));
        assert_eq!(format!("{d}"), "2026-12-06");
    }
}
