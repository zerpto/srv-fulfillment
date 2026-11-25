/// Where a delivery stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Draft,
    /// A draft being posted: inventory was asked to move the stock, and the
    /// outcome is not yet recorded. The API shows it as `draft`.
    Posting,
    Posted,
}

impl Status {
    /// As stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Posting => "posting",
            Self::Posted => "posted",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        [Self::Draft, Self::Posting, Self::Posted]
            .into_iter()
            .find(|status| status.as_str() == value)
    }

    /// The stored statuses the API shows as `value`; `None` for a status the
    /// API does not have.
    #[must_use]
    pub fn shown_as(value: &str) -> Option<&'static [Self]> {
        match value {
            "draft" => Some(&[Self::Draft, Self::Posting]),
            "posted" => Some(&[Self::Posted]),
            _ => None,
        }
    }

    /// The API's name of this status.
    #[must_use]
    pub const fn api(self) -> &'static str {
        match self {
            Self::Posting => "draft",
            other => other.as_str(),
        }
    }
}
