use super::Model;
use crate::models::delivery_lines;

/// A delivery with what an API response needs.
#[derive(Debug)]
pub struct Detail {
    pub delivery: Model,
    pub lines: Vec<delivery_lines::Model>,
}
