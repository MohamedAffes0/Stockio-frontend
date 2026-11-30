//! The cart as `/cart` returns it. Amounts are text, as in JSON.

use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Cart {
    /// In the order the products were added.
    pub items: Vec<CartItem>,
    /// Available items only, before the promotions.
    pub subtotal: String,
    pub discount_total: String,
    /// Available items only, promotions applied.
    pub total: String,
}

#[derive(Clone, Deserialize, PartialEq)]
pub struct CartItem {
    pub product_id: i64,
    pub name: String,
    /// Main picture.
    pub image: Option<String>,
    pub unit_price: String,
    pub quantity: i32,
    /// Price times quantity, before the promotion.
    pub subtotal: String,
    /// `0` without a promotion.
    pub promo_percent: String,
    /// What the line costs.
    pub total: String,
    /// `false` if the product is not sold any more or its stock is too low.
    pub available: bool,
}

impl Cart {
    /// Units in the cart, shown by the header.
    pub fn units(&self) -> u64 {
        self.items
            .iter()
            .map(|item| item.quantity.max(0) as u64)
            .sum()
    }

    /// Units that can be ordered: the amounts count only these.
    pub fn available_units(&self) -> u64 {
        self.items
            .iter()
            .filter(|item| item.available)
            .map(|item| item.quantity.max(0) as u64)
            .sum()
    }
}
