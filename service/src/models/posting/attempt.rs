use chrono::{DateTime, Duration, FixedOffset, Utc};
use uuid::Uuid;

use super::StockPosting;

/// One request's hold on a document in `posting`: while it lasts, no other
/// request asks inventory about the document, so a refusal cannot arrive
/// beside an attempt that succeeds.
#[derive(Debug, Clone)]
pub struct Attempt {
    pub token: Uuid,
    /// What is asked of inventory: the stored posting.
    pub posting: StockPosting,
}

impl Attempt {
    /// How long a hold lasts when the request never gives it up (a crash). A
    /// gRPC call times out well before this.
    const LEASE_SECONDS: i64 = 60;

    #[must_use]
    pub fn new(posting: StockPosting) -> Self {
        Self {
            token: Uuid::now_v7(),
            posting,
        }
    }

    /// When a hold taken now runs out.
    #[must_use]
    pub fn expiry() -> DateTime<FixedOffset> {
        (Utc::now() + Duration::seconds(Self::LEASE_SECONDS)).fixed_offset()
    }

    /// Whether a hold that runs out at `until` is still on.
    #[must_use]
    pub fn is_held(until: Option<DateTime<FixedOffset>>) -> bool {
        until.is_some_and(|until| until > Utc::now())
    }
}
