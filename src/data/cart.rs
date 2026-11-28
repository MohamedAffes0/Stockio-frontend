//! The cart as `/cart` returns it. Amounts are text, as in JSON.

use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Cart {
    /// In the order the products were added.
    pub items: Vec<CartItem>,
    /// Available items only, promotions applied.
    pub total: String,
}

#[derive(Clone, Deserialize)]
pub struct CartItem {
    pub product_id: i64,
    pub quantity: i32,
}

impl Cart {
    /// Units in the cart, shown by the header.
    pub fn units(&self) -> u64 {
        self.items
            .iter()
            .map(|item| item.quantity.max(0) as u64)
            .sum()
    }
}
