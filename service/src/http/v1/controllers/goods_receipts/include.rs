use zerpto_core::http::problem::Problem;

/// The relations `?include=` asks to embed.
#[derive(Debug, Default, Clone, Copy)]
#[allow(clippy::struct_excessive_bools)]
pub(super) struct Include {
    pub vendor: bool,
    pub warehouse: bool,
    pub purchase_orders: bool,
    pub items: bool,
}

impl Include {
    pub fn parse(value: Option<&str>) -> Result<Self, Problem> {
        let mut include = Self::default();
        for part in value.unwrap_or_default().split(',').map(str::trim) {
            match part {
                "" => {}
                "vendor" => include.vendor = true,
                "warehouse" => include.warehouse = true,
                "purchase_orders" => include.purchase_orders = true,
                // The lines' items hang off the orders, so it asks for them.
                "purchase_orders.items" => {
                    include.purchase_orders = true;
                    include.items = true;
                }
                _ => {
                    return Err(Problem::bad_request(
                        "invalid_include",
                        "`include` must list `vendor`, `warehouse`, `purchase_orders` and `purchase_orders.items`, separated by commas.",
                    )
                    .field("include"))
                }
            }
        }
        Ok(include)
    }
}
