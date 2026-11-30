//! Orders of the connected client.

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::{models::Delivery, shop::order::PlacedOrder};

/// Largest page the backend gives.
const PAGE_SIZE: usize = 100;

#[derive(Deserialize)]
struct Page<T> {
    items: Vec<T>,
    total: usize,
}

/// Reads every page of a list: filters and counts need all of it.
async fn every<T: DeserializeOwned>(path: &str) -> Result<Vec<T>, ApiError> {
    let mut items = Vec::new();
    loop {
        let url = format!("{path}?limit={PAGE_SIZE}&offset={}", items.len());
        let page: Page<T> = authorized::get(&url).await?;
        let empty = page.items.is_empty();
        items.extend(page.items);
        if empty || items.len() >= page.total {
            return Ok(items);
        }
    }
}

/// The client's orders, most recent first, without their items.
pub async fn all() -> Result<Vec<PlacedOrder>, ApiError> {
    every("/orders").await
}

/// The deliveries of the client's orders.
pub async fn deliveries() -> Result<Vec<Delivery>, ApiError> {
    every("/deliveries").await
}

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
