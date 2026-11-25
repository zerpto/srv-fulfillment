use chrono::{DateTime, Utc};
use prost_types::Timestamp;

/// A peer's timestamp; `None` when it sent none or one out of range.
pub(super) fn time(value: Option<Timestamp>) -> Option<DateTime<Utc>> {
    value.and_then(|t| DateTime::from_timestamp(t.seconds, u32::try_from(t.nanos).ok()?))
}
