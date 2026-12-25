//! Postgres mapping, enabled by the `sqlx` feature.
//!
//! Binary wire formats, the same as sqlx's chrono support:
//! - `timestamptz`: `i64` microseconds since 2000-01-01T00:00:00Z.
//! - `date`: `i32` days since 2000-01-01.
//!
//! Text is accepted on decode too, for simple-protocol results.

use crate::datetime::NANOS_PER_SEC;
use crate::format::{parse_naive_date, parse_postgres_text};
use crate::{DateTime, NaiveDate};
use sqlx::Type;
use sqlx::decode::Decode;
use sqlx::encode::{Encode, IsNull};
use sqlx::error::BoxDynError;
use sqlx::postgres::types::Oid;
use sqlx::postgres::{
    PgArgumentBuffer, PgHasArrayType, PgTypeInfo, PgValueFormat, PgValueRef, Postgres,
};
use std::mem;

/// 2000-01-01T00:00:00Z in Unix nanoseconds.
const PG_EPOCH_NANOS: i64 = 946_684_800 * NANOS_PER_SEC;
/// 2000-01-01 in days since 1970-01-01.
const PG_EPOCH_DAYS: i64 = 10_957;

impl Type<Postgres> for DateTime {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_oid(Oid(1184))
    }
}

impl PgHasArrayType for DateTime {
    fn array_type_info() -> PgTypeInfo {
        PgTypeInfo::with_oid(Oid(1185))
    }
}

impl Encode<'_, Postgres> for DateTime {
    fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> Result<IsNull, BoxDynError> {
        // Truncates sub-microsecond digits toward zero, as the chrono-based encoder did.
        let micros = (self.unix_nanos() - PG_EPOCH_NANOS) / 1_000;
        Encode::<Postgres>::encode(micros, buf)
    }

    fn size_hint(&self) -> usize {
        mem::size_of::<i64>()
    }
}

impl<'r> Decode<'r, Postgres> for DateTime {
    fn decode(value: PgValueRef<'r>) -> Result<Self, BoxDynError> {
        match value.format() {
            PgValueFormat::Binary => {
                let micros: i64 = Decode::<Postgres>::decode(value)?;
                let nanos = micros
                    .checked_mul(1_000)
                    .and_then(|n| n.checked_add(PG_EPOCH_NANOS))
                    .ok_or("timestamptz value is outside the DateTime range")?;
                DateTime::from_unix_nanos(nanos)
                    .ok_or_else(|| "timestamptz value is outside the DateTime range".into())
            }
            PgValueFormat::Text => Ok(parse_postgres_text(value.as_str()?)?),
        }
    }
}

impl Type<Postgres> for NaiveDate {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_oid(Oid(1082))
    }
}

impl PgHasArrayType for NaiveDate {
    fn array_type_info() -> PgTypeInfo {
        PgTypeInfo::with_oid(Oid(1182))
    }
}

impl Encode<'_, Postgres> for NaiveDate {
    fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> Result<IsNull, BoxDynError> {
        let days = self.days_since_epoch() - PG_EPOCH_DAYS;
        let days: i32 = days
            .try_into()
            .map_err(|_| format!("{self} would overflow the binary encoding for Postgres DATE"))?;
        Encode::<Postgres>::encode(days, buf)
    }

    fn size_hint(&self) -> usize {
        mem::size_of::<i32>()
    }
}

impl<'r> Decode<'r, Postgres> for NaiveDate {
    fn decode(value: PgValueRef<'r>) -> Result<Self, BoxDynError> {
        match value.format() {
            PgValueFormat::Binary => {
                let days: i32 = Decode::<Postgres>::decode(value)?;
                Ok(NaiveDate::from_days_since_epoch(
                    i64::from(days) + PG_EPOCH_DAYS,
                ))
            }
            PgValueFormat::Text => Ok(parse_naive_date(value.as_str()?)?),
        }
    }
}
