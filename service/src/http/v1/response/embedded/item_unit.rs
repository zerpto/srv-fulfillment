use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_proto::inventory::v1::ItemUnit as PeerItemUnit;

use super::Money;

/// Another unit of an item.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct ItemUnit {
    pub unit: String,
    pub factor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sales_price: Option<Money>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub purchase_price: Option<Money>,
}

impl From<PeerItemUnit> for ItemUnit {
    fn from(unit: PeerItemUnit) -> Self {
        Self {
            unit: unit.unit,
            factor: unit.factor,
            sales_price: unit.sales_price.map(Into::into),
            purchase_price: unit.purchase_price.map(Into::into),
        }
    }
}
