use super::{Movement, Refusal};

/// What inventory answered to a stock posting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostingAnswer {
    /// Applied, by this call or an earlier identical one.
    Posted(Vec<Movement>),
    /// Nothing is applied.
    Refused(Refusal),
    /// The document was already applied with a different request.
    Conflict,
}
