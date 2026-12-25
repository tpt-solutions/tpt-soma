//! serde support. The JSON text must match the chrono release this crate
//! replaces, because the audit ledger hashes it.

use crate::format::{parse_naive_date, parse_rfc3339, rfc3339};
use crate::{DateTime, NaiveDate};
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

impl Serialize for DateTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&rfc3339(self, "Z"))
    }
}

struct DateTimeVisitor;

impl Visitor<'_> for DateTimeVisitor {
    type Value = DateTime;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an RFC 3339 date-time string")
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<DateTime, E> {
        parse_rfc3339(v).map_err(E::custom)
    }
}

impl<'de> Deserialize<'de> for DateTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(DateTimeVisitor)
    }
}

impl Serialize for NaiveDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

struct NaiveDateVisitor;

impl Visitor<'_> for NaiveDateVisitor {
    type Value = NaiveDate;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a YYYY-MM-DD date string")
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<NaiveDate, E> {
        parse_naive_date(v).map_err(E::custom)
    }
}

impl<'de> Deserialize<'de> for NaiveDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(NaiveDateVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Duration, TimeZone, Utc};

    #[test]
    fn json_matches_chrono_output() {
        let base = Utc.with_ymd_and_hms(2026, 12, 26, 10, 0, 0).unwrap();
        assert_eq!(
            serde_json::to_string(&base).unwrap(),
            "\"2026-12-26T10:00:00Z\""
        );
        let micro = base + Duration::microseconds(123_456);
        assert_eq!(
            serde_json::to_string(&micro).unwrap(),
            "\"2026-12-26T10:00:00.123456Z\""
        );
        let nano = base + Duration::nanoseconds(123_456_789);
        assert_eq!(
            serde_json::to_string(&nano).unwrap(),
            "\"2026-12-26T10:00:00.123456789Z\""
        );
        let date = NaiveDate::from_ymd_opt(2026, 2, 28).unwrap();
        assert_eq!(serde_json::to_string(&date).unwrap(), "\"2026-02-28\"");
    }

    #[test]
    fn json_parse() {
        let t: DateTime = serde_json::from_str("\"2026-12-26T12:00:00.5+02:00\"").unwrap();
        assert_eq!(t.to_rfc3339(), "2026-12-26T10:00:00.500+00:00");
        assert!(serde_json::from_str::<DateTime>("\"2026-12-26 10:00:00\"").is_err());
        let d: NaiveDate = serde_json::from_str("\"2024-02-29\"").unwrap();
        assert_eq!(d.to_string(), "2024-02-29");
    }
}
