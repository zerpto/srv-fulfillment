//! Handlers of the `/v1/purchasing/receipts` endpoints.

mod cancel;
mod confirm;
mod create;
// Files are off: fulfillment has no object storage. They are to go through relay.
// mod delivery_note;
mod embed;
// mod evidences;
mod find;
mod include;
mod list;
mod respond;
mod show;
mod update;

pub use cancel::cancel;
pub use confirm::confirm;
pub use create::create;
// pub use delivery_note::delivery_note;
// pub use evidences::evidences;
pub use list::list;
pub use show::show;
pub use update::update;
