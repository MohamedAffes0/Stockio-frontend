//! Orders of the connected client.

use serde::Serialize;

use super::{
    ApiError, authorized,
    save::{self, SaveError},
};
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

pub async fn find(id: i64) -> Result<PlacedOrder, ApiError> {
    authorized::get(&format!("/orders/{id}")).await
}

/// Possible until the order is shipped.
pub async fn cancel(id: i64) -> Result<(), SaveError> {
    save::post(&format!("/orders/{id}/cancel"), &()).await?;
    Ok(())
}
