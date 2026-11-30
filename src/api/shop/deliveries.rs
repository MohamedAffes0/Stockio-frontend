//! Deliveries of the connected client's orders.

use serde::{Deserialize, Serialize};

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::models::Delivery;

#[derive(Deserialize)]
struct List {
    items: Vec<Delivery>,
}

/// The delivery of an order, once a carrier has it.
pub async fn of_order(order_id: i64) -> Result<Option<Delivery>, ApiError> {
    let list: List = authorized::get(&format!("/deliveries?order_id={order_id}&limit=1")).await?;
    Ok(list.items.into_iter().next())
}

#[derive(Serialize)]
struct Rating {
    rating: u8,
}

/// Creates or replaces the rating of a delivery received, from 1 to 5.
pub async fn rate(id: i64, rating: u8) -> Result<(), SaveError> {
    save::put(&format!("/deliveries/{id}/rating"), &Rating { rating }).await?;
    Ok(())
}
