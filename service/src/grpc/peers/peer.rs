use sea_orm::prelude::Decimal;
use tonic::Status;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

/// A service this one asks over gRPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Peer {
    Partner,
    Accounting,
    Inventory,
    Order,
}

impl Peer {
    /// The `503` every call to this peer fails closed with.
    #[must_use]
    pub fn unavailable(self) -> Problem {
        let (code, message) = match self {
            Self::Partner => (
                "partner_unavailable",
                "The vendor could not be checked. Try again shortly.",
            ),
            Self::Accounting => (
                "accounting_unavailable",
                "The accounting period could not be checked. Try again shortly.",
            ),
            Self::Inventory => (
                "inventory_unavailable",
                "Inventory could not be reached. Try again shortly.",
            ),
            Self::Order => (
                "order_unavailable",
                "The order could not be checked. Try again shortly.",
            ),
        };
        Problem::service_unavailable(code, message)
    }

    /// Logs a failed call and answers [`Peer::unavailable`].
    #[must_use]
    pub fn failed(self, status: &Status) -> Problem {
        tracing::error!(peer = ?self, %status, "peer gRPC call failed");
        self.unavailable()
    }

    /// Logs an answer that breaks the contract and answers
    /// [`Peer::unavailable`].
    #[must_use]
    pub fn broken(self, what: &str) -> Problem {
        tracing::error!(peer = ?self, what, "peer sent a broken answer");
        self.unavailable()
    }

    /// An id this peer sent. One that cannot be read is a broken answer, not
    /// a missing record.
    ///
    /// # Errors
    ///
    /// [`Peer::unavailable`].
    pub fn uuid(self, text: &str) -> Result<Uuid, Problem> {
        Uuid::parse_str(text).map_err(|_| self.broken("malformed id"))
    }

    /// A decimal string this peer sent.
    ///
    /// # Errors
    ///
    /// [`Peer::unavailable`].
    pub fn decimal(self, text: &str) -> Result<Decimal, Problem> {
        text.parse().map_err(|_| self.broken("malformed decimal"))
    }
}
