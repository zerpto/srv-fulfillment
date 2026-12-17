//! What goods receipts and deliveries share to post a document.
//!
//! That is the stock posting asked of inventory, the attempt that holds a document
//! while it is asked, and the event published once the document is posted.
//!
//! A confirm goes: ask the peers that can refuse; in one transaction move the
//! draft to `posting` and store the [`StockPosting`]; ask inventory with no
//! transaction open; then, in one transaction, move it to `posted` and put the
//! event in the outbox. A refusal moves it back to draft. When the answer or
//! the local commit is lost it stays in `posting`, which nothing can edit or
//! cancel, and an identical confirm sends the stored posting again.

mod attempt;
mod lock_tenant;
mod movement;
mod posted_event;
mod posted_line;
mod posted_movement;
mod posting_answer;
mod posting_line;
mod refusal;
mod source;
mod stock_posting;

pub use attempt::Attempt;
pub use lock_tenant::lock_tenant;
pub use movement::Movement;
pub use posted_event::PostedEvent;
pub use posted_line::PostedLine;
pub use posted_movement::PostedMovement;
pub use posting_answer::PostingAnswer;
pub use posting_line::PostingLine;
pub use refusal::Refusal;
pub use source::Source;
pub use stock_posting::StockPosting;
