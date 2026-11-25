use uuid::Uuid;
use zerpto_fulfillment::http::IdKind;

/// The users and records the stand-ins know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixture {
    /// May do everything.
    Owner,
    /// Holds only the `.read` permissions.
    Reader,
    /// Holds nothing.
    Outsider,
    Vendor,
    /// Has no order.
    OtherVendor,
    /// Holds 100 of `Item`.
    Warehouse,
    /// Holds nothing.
    EmptyWarehouse,
    ArchivedWarehouse,
    /// Stocked goods.
    Item,
    /// A service, never stocked.
    ServiceItem,
    /// An approved order of `Vendor`: `PaperLine` and `ServiceLine`.
    PurchaseOrder,
    /// 100 of `Item` for 5,200,000.
    PaperLine,
    /// 5 of `ServiceItem` for 500,000.
    ServiceLine,
    /// Another approved order of `Vendor`: `SecondLine`.
    SecondPurchaseOrder,
    /// 10 of `Item` for 520,000.
    SecondLine,
    /// A confirmed order: `SoldPaperLine` and `SoldServiceLine`.
    SalesOrder,
    /// 50 of `Item`.
    SoldPaperLine,
    /// 2 of `ServiceItem`.
    SoldServiceLine,
    /// The account the order lines are booked to.
    Account,
    /// The customer of `SalesOrder`.
    Customer,
}

impl Fixture {
    pub const fn uuid(self) -> Uuid {
        Uuid::from_u128(0x0192_f000_0000_7000_8000_0000_0000_0000 + self as u128)
    }

    /// The API id; users are written as IAM writes them.
    pub fn id(self) -> String {
        let kind = match self {
            Self::Owner | Self::Reader | Self::Outsider => return format!("usr-{}", self.uuid()),
            Self::Customer => return format!("cus-{}", self.uuid()),
            Self::Vendor | Self::OtherVendor => IdKind::Vendor,
            Self::Warehouse | Self::EmptyWarehouse | Self::ArchivedWarehouse => IdKind::Warehouse,
            Self::Item | Self::ServiceItem => IdKind::Item,
            Self::PurchaseOrder | Self::SecondPurchaseOrder => IdKind::PurchaseOrder,
            Self::PaperLine | Self::ServiceLine | Self::SecondLine => IdKind::PurchaseOrderLine,
            Self::SalesOrder => IdKind::SalesOrder,
            Self::SoldPaperLine | Self::SoldServiceLine => IdKind::SalesOrderLine,
            Self::Account => IdKind::Account,
        };
        kind.ids().encode(&self.uuid())
    }
}
