//! Stand-ins for IAM and the peers on the port `config/test.yaml` points at,
//! fixed records they know, signed tokens and request helpers.

mod accounting_stub;
mod call;
mod fixture;
mod forget_customers;
mod iam_stub;
mod inventory_stub;
// Only the file downloads used it; they are off with the uploads.
// mod local;
mod order_stub;
mod partner_stub;
mod stored_customers;
mod stub;
mod stub_state;
mod stubs;
mod token_for;
// Files are off: fulfillment has no object storage. They are to go through relay.
// mod upload;

pub use call::call;
pub use fixture::Fixture;
pub use forget_customers::forget_customers;
// pub use local::local;
pub use stored_customers::stored_customers;
pub use stubs::Stubs;
pub use token_for::token_for;
// pub use upload::upload;
