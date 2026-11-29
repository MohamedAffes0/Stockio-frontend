//! Orders of the connected client.

use serde::Serialize;

use super::save::{self, SaveError};
use crate::data::order::PlacedOrder;

/// What `POST /orders` asks for; the products are those of the cart.
#[derive(Serialize)]
pub struct NewOrder {
    pub governorate: String,
    pub delivery_address: String,
    pub delivery_phone: String,
    pub payment_method: &'static str,
    pub coupon_code: Option<String>,
}

pub async fn create(order: &NewOrder) -> Result<PlacedOrder, SaveError> {
    let response = save::post("/orders", order).await?;
    Ok(response.json().await?)
}
