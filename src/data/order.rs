//! An order as `/orders/{id}` returns it. Amounts and dates are text.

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
}
