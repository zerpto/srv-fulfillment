/// What a list of documents can be sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    CreatedAt,
    /// The received or delivery date.
    DocumentDate,
    Number,
}
