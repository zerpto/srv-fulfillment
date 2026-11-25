/// The kind of document that moves stock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Adds stock.
    GoodsReceipt,
    /// Takes stock.
    Delivery,
}

impl Source {
    /// A document's (positive) quantity as the movement writes it.
    #[must_use]
    pub fn signed(self, quantity: &str) -> String {
        match self {
            Self::GoodsReceipt => quantity.to_string(),
            Self::Delivery => format!("-{quantity}"),
        }
    }

    /// The event published once such a document is posted.
    #[must_use]
    pub const fn event_type(self) -> &'static str {
        match self {
            Self::GoodsReceipt => "goods_receipt.posted",
            Self::Delivery => "delivery.posted",
        }
    }

    /// The subject of [`Source::event_type`].
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::GoodsReceipt => "zerpto.fulfillment.goods_receipt.posted",
            Self::Delivery => "zerpto.fulfillment.delivery.posted",
        }
    }
}
