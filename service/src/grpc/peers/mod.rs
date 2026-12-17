//! What this service asks of its peers over gRPC.
//!
//! Every call fails closed with
//! `503` when the peer cannot answer, `unimplemented` included. Never call one
//! while a database transaction is open: ask first and pass the answer in.
//!
//! - Partner (`zerpto.partner.v1`): `vendor`.
//! - Accounting (`zerpto.accounting.v1`): `period_closed`.
//! - Inventory (`zerpto.inventory.v1`): `warehouse`, `items`,
//!   `post_stock_movements`.
//! - Order (`zerpto.order.v1`): `purchase_order_lines`, `purchase_orders`,
//!   `sales_order`.

mod items;
mod peer;
mod peer_clients;
mod peer_order_line;
mod peer_sales_line;
mod peer_sales_order;
mod peer_settings;
mod period_closed;
mod post_stock_movements;
mod purchase_order_lines;
mod purchase_orders;
mod sales_order;
mod vendor;
mod warehouse;

pub use items::items;
pub use peer::Peer;
pub use peer_clients::PeerClients;
pub use peer_order_line::PeerOrderLine;
pub use peer_sales_line::PeerSalesLine;
pub use peer_sales_order::PeerSalesOrder;
pub use peer_settings::PeerSettings;
pub use period_closed::period_closed;
pub use post_stock_movements::post_stock_movements;
pub use purchase_order_lines::purchase_order_lines;
pub use purchase_orders::purchase_orders;
pub use sales_order::sales_order;
pub use vendor::vendor;
pub use warehouse::warehouse;
