//! Deliveries of the connected client's orders.

use serde::Deserialize;

use super::{ApiError, authorized};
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
