//! Request tests of the goods receipts, ported from the monolith.

mod a_draft_can_be_changed_and_cancelled;
mod a_lost_posting_reply_is_recovered_by_a_retry;
mod a_silent_peer_refuses_with_503;
mod confirming_moves_stock_and_publishes_the_event;
mod create;
mod create_and_get_a_draft_receipt;
mod create_validates_the_input;
// Files are off: fulfillment has no object storage. They are to go through relay.
// mod files_are_checked_and_stored;
mod include_embeds_the_peers_records;
mod list_filters_sorts_and_pages;
mod permissions_and_tenant_isolation;
mod receipt_body;
mod refusals_leave_a_draft;
mod the_same_idempotency_key_acts_once;
