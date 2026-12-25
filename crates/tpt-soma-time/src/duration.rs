use std::fmt;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

const NANOS_PER_MICRO: i64 = 1_000;
const NANOS_PER_MILLI: i64 = 1_000_000;
const NANOS_PER_SEC: i64 = 1_000_000_000;
const NANOS_PER_MIN: i64 = 60 * NANOS_PER_SEC;
const NANOS_PER_HOUR: i64 = 60 * NANOS_PER_MIN;
const NANOS_PER_DAY: i64 = 24 * NANOS_PER_HOUR;

/// A signed span of time, stored as whole nanoseconds.
///
/// Range is about ±292 years. Constructors panic when the value does not fit,
/// matching the behaviour of the chrono type this replaces.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Duration {
    nanos: i64,
}

fn scale(value: i64, factor: i64, unit: &str) -> Duration {
    match value.checked_mul(factor) {
        Some(nanos) => Duration { nanos },
        None => panic!("Duration::{unit} out of bounds"),
    }
}

impl Duration {
    pub const ZERO: Duration = Duration { nanos: 0 };

    pub fn nanoseconds(n: i64) -> Self {
        Duration { nanos: n }
    }

    pub fn microseconds(n: i64) -> Self {
        scale(n, NANOS_PER_MICRO, "microseconds")
    }

    pub fn milliseconds(n: i64) -> Self {
        scale(n, NANOS_PER_MILLI, "milliseconds")
    }

    pub fn seconds(n: i64) -> Self {
        scale(n, NANOS_PER_SEC, "seconds")
    }

    pub fn minutes(n: i64) -> Self {
        scale(n, NANOS_PER_MIN, "minutes")
    }

    pub fn hours(n: i64) -> Self {
        scale(n, NANOS_PER_HOUR, "hours")
    }

    pub fn days(n: i64) -> Self {
        scale(n, NANOS_PER_DAY, "days")
    }

    /// Whole seconds, truncated toward zero.
    pub fn num_seconds(&self) -> i64 {
        self.nanos / NANOS_PER_SEC
    }

    /// Whole minutes, truncated toward zero.
    pub fn num_minutes(&self) -> i64 {
        self.nanos / NANOS_PER_MIN
    }

    /// Whole hours, truncated toward zero.
    pub fn num_hours(&self) -> i64 {
        self.nanos / NANOS_PER_HOUR
    }

    /// Whole days, truncated toward zero.
    pub fn num_days(&self) -> i64 {
        self.nanos / NANOS_PER_DAY
    }

    /// Whole milliseconds, truncated toward zero.
    pub fn num_milliseconds(&self) -> i64 {
        self.nanos / NANOS_PER_MILLI
    }

    /// Whole microseconds, truncated toward zero.
    pub fn num_microseconds(&self) -> i64 {
        self.nanos / NANOS_PER_MICRO
    }

    pub fn num_nanoseconds(&self) -> i64 {
        self.nanos
    }

    pub fn is_zero(&self) -> bool {
        self.nanos == 0
    }

    pub fn checked_add(self, rhs: Duration) -> Option<Duration> {
        self.nanos
            .checked_add(rhs.nanos)
            .map(|nanos| Duration { nanos })
    }

    pub fn checked_mul(self, rhs: i64) -> Option<Duration> {
        self.nanos.checked_mul(rhs).map(|nanos| Duration { nanos })
    }

    pub fn checked_sub(self, rhs: Duration) -> Option<Duration> {
        self.nanos
            .checked_sub(rhs.nanos)
            .map(|nanos| Duration { nanos })
    }
}

impl Add for Duration {
    type Output = Duration;

    fn add(self, rhs: Duration) -> Duration {
        self.checked_add(rhs)
            .expect("Duration + Duration overflowed")
    }
}

impl Sub for Duration {
    type Output = Duration;

    fn sub(self, rhs: Duration) -> Duration {
        self.checked_sub(rhs)
            .expect("Duration - Duration overflowed")
    }
}

impl AddAssign for Duration {
    fn add_assign(&mut self, rhs: Duration) {
        *self = *self + rhs;
    }
}

impl SubAssign for Duration {
    fn sub_assign(&mut self, rhs: Duration) {
        *self = *self - rhs;
    }
}

impl Mul<i64> for Duration {
    type Output = Duration;

    fn mul(self, rhs: i64) -> Duration {
        self.checked_mul(rhs).expect("Duration * i64 overflowed")
    }
}

impl Neg for Duration {
    type Output = Duration;

    fn neg(self) -> Duration {
        Duration { nanos: -self.nanos }
    }
}

impl fmt::Debug for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let secs = self.nanos / NANOS_PER_SEC;
        let sub = self.nanos % NANOS_PER_SEC;
        if sub == 0 {
            write!(f, "Duration({secs}s)")
        } else {
            write!(f, "Duration({secs}s {sub}ns)")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructors_and_truncating_accessors() {
        assert_eq!(Duration::hours(2).num_minutes(), 120);
        assert_eq!(Duration::days(1).num_hours(), 24);
        assert_eq!(Duration::milliseconds(-123).num_milliseconds(), -123);
        // Negative sub-second values truncate toward zero, as chrono did.
        assert_eq!(Duration::microseconds(-123_456).num_seconds(), 0);
        assert_eq!(Duration::microseconds(-123_456).num_milliseconds(), -123);
        assert_eq!(Duration::nanoseconds(123_456).num_microseconds(), 123);
    }

    #[test]
    #[should_panic(expected = "Duration::days out of bounds")]
    fn constructor_panics_on_overflow() {
        let _ = Duration::days(i64::MAX / 2);
    }
}
