use zerpto_core::http::ids::ApiIds;

/// The API id prefixes this service reads and writes.
///
/// `zerpto-core` registers
/// none. Fulfillment owns the goods receipt and delivery kinds; the others are
/// references to records of other services, and must match the owner's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdKind {
    /// Owned by IAM; only read from the token.
    Tenant,
    /// Owned by IAM.
    Approval,
    /// Owned by reference-data.
    Region,
    /// Owned by partner.
    Vendor,
    /// Owned by partner.
    Customer,
    /// Owned by inventory.
    Warehouse,
    /// Owned by inventory.
    Item,
    /// Owned by accounting.
    Account,
    /// Owned by the tax service.
    TaxRate,
    /// Owned by quotation.
    Rfq,
    /// Owned by order.
    PurchaseOrder,
    /// Owned by order.
    PurchaseOrderLine,
    /// Owned by order.
    SalesOrder,
    /// Owned by order.
    SalesOrderLine,
    GoodsReceipt,
    GoodsReceiptLine,
    DeliveryNote,
    Evidence,
    Delivery,
    DeliveryLine,
}

impl IdKind {
    /// The ids of this kind: `<prefix>-<uuid>`.
    #[must_use]
    pub const fn ids(self) -> ApiIds<'static> {
        ApiIds::new(match self {
            Self::Tenant => "ten",
            Self::Approval => "apr",
            Self::Region => "reg",
            Self::Vendor => "vnd",
            Self::Customer => "cus",
            Self::Warehouse => "whs",
            Self::Item => "itm",
            Self::Account => "acc",
            Self::TaxRate => "tax",
            Self::Rfq => "rfq",
            Self::PurchaseOrder => "po",
            Self::PurchaseOrderLine => "pol",
            Self::SalesOrder => "so",
            Self::SalesOrderLine => "sol",
            Self::GoodsReceipt => "gr",
            Self::GoodsReceiptLine => "grl",
            Self::DeliveryNote => "grdn",
            Self::Evidence => "gre",
            Self::Delivery => "dn",
            Self::DeliveryLine => "dnl",
        })
    }
}
