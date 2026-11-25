//! Request tests of the deliveries, ported from the monolith.

mod a_lost_posting_reply_is_recovered_by_a_retry;
mod create;
mod create_validates_the_input;
mod delivery_body;
mod list_permissions_and_isolation;
mod posting_needs_the_stock;
mod posting_takes_stock_out_and_publishes_the_event;
