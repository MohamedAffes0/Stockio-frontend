//! Orders as `/orders` and `/orders/{id}` return them. Amounts and dates are text.

use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct PlacedOrder {
    pub id: i64,
    /// `pending`, `confirmed`, `shipped`, `delivered`, `cancelled` or `returned`.
    pub status: String,
    pub ordered_at: String,
    pub governorate: String,
    pub delivery_address: Option<String>,
    pub delivery_phone: Option<String>,
    pub total: String,
    pub payment_method: Option<String>,
    pub coupon_code: Option<String>,
    /// Only sent by `/orders/{id}`.
    #[serde(default)]
    pub items: Vec<OrderLine>,
}

#[derive(Clone, Deserialize)]
pub struct OrderLine {
    pub product_id: i64,
    pub name: String,
    pub quantity: u32,
}
