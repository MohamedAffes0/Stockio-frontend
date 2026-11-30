//! Orders as `/orders` and `/orders/{id}` return them. Amounts and dates are text.

use serde::Deserialize;

use crate::format;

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
    pub shipping_fee: String,
    /// `pending`, `paid`, `failed` or `refunded`.
    pub payment_status: Option<String>,
    /// Only sent by `/orders/{id}`.
    #[serde(default)]
    pub items: Vec<OrderLine>,
}

impl OrderLine {
    /// What the line costs after its promotion, in millimes.
    pub fn millimes(&self) -> Option<i64> {
        let gross = format::thousandths(&self.unit_price)? * i64::from(self.quantity);
        Some(gross - format::thousandths(&self.discount_amount)?)
    }
}

#[derive(Clone, Deserialize)]
pub struct OrderLine {
    pub product_id: i64,
    pub name: String,
    pub quantity: i32,
    /// Price when the order was placed, before the promotion.
    pub unit_price: String,
    /// Promotion on the whole line.
    pub discount_amount: String,
}
