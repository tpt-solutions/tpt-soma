//! tpt-soma-time: the UTC date and time types used across tpt-soma.
//!
//! This is an in-house replacement for the `chrono` crate. It covers only the
//! API surface the platform uses: a UTC instant ([`DateTime`]), signed
//! durations ([`Duration`]), calendar dates ([`NaiveDate`]), RFC 3339 text,
//! serde, and Postgres `timestamptz` / `date` columns (feature `sqlx`).
//!
//! Output formats are byte-compatible with the chrono release it replaces.
//! The audit ledger hashes timestamp text, so changing a format here breaks
//! verification of existing records.
//!
//! Not supported: time zones other than UTC, leap seconds, and dates outside
//! the roughly 1677–2262 range of nanosecond `i64` storage.

mod civil;
mod date;
mod datetime;
mod duration;
mod format;
mod serde_impl;
#[cfg(feature = "sqlx")]
mod sqlx_impl;

pub use date::{Days, NaiveDate};
pub use datetime::{DateTime, TimeZone, Utc};
pub use duration::Duration;
pub use format::{ParseError, parse_naive_date, parse_postgres_text, parse_rfc3339};
