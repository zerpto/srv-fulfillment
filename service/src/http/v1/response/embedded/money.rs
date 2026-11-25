use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_proto::inventory::v1::Money as PeerMoney;

/// An amount of money with its currency.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Money {
    pub amount: String,
    pub currency: String,
}

impl From<PeerMoney> for Money {
    fn from(money: PeerMoney) -> Self {
        Self {
            amount: money.amount,
            currency: money.currency,
        }
    }
}
