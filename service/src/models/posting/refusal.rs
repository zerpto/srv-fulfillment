/// Why inventory applied nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    InsufficientStock,
    UnknownWarehouse,
    UnknownItem,
}
