use uuid::Uuid;

use crate::grpc::parse_id::parse_id;

/// Where the next page starts: after this receipt's line at `position`.
#[must_use]
pub fn write(receipt_id: Uuid, position: i64) -> String {
    format!("{receipt_id}:{position}")
}

/// What [`write`] wrote; `None` for anything else.
#[must_use]
pub fn read(token: &str) -> Option<(Uuid, i64)> {
    let (receipt_id, position) = token.split_once(':')?;
    Some((parse_id(receipt_id)?, position.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::{read, write};

    #[test]
    fn a_token_reads_back() {
        let id = Uuid::from_u128(7);
        assert_eq!(read(&write(id, 3)), Some((id, 3)));
        for bad in ["", "3", "x:3", "00000000-0000-0000-0000-000000000007:x"] {
            assert_eq!(read(bad), None, "{bad}");
        }
    }
}
