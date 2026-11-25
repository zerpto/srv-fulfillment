//! Records of other services embedded by `?include=`, as the contract's shared
//! schemas write them. Read from their owners over gRPC and never stored.

mod address;
mod item;
mod item_unit;
mod money;
mod peer_id;
mod purchase_order;
mod purchase_order_line;
mod time;
mod vendor;
mod warehouse;

pub use address::Address;
pub use item::Item;
pub use item_unit::ItemUnit;
pub use money::Money;
pub use purchase_order::PurchaseOrder;
pub use purchase_order_line::PurchaseOrderLine;
pub use vendor::Vendor;
pub use warehouse::Warehouse;
