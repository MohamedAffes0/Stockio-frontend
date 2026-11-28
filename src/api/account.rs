//! The coupon and the delivery of the connected client.

use serde::{Deserialize, de::DeserializeOwned};

use super::{ApiError, authorized};
use crate::data::models::{Coupon, Delivery, Order};

#[derive(Deserialize)]
struct List<T> {
    items: Vec<T>,
}

async fn first<T: DeserializeOwned>(path: &str) -> Result<Option<T>, ApiError> {
    let list: List<T> = authorized::get(path).await?;
    Ok(list.items.into_iter().next())
}

/// A coupon the client can still use, if any.
pub async fn coupon() -> Result<Option<Coupon>, ApiError> {
    // The backend only lists usable coupons to a client.
    first("/coupons?limit=1").await
}

/// The order being delivered: on its way, or else given to a carrier.
pub async fn current_delivery() -> Result<Option<(Delivery, Order)>, ApiError> {
    let delivery = match first("/deliveries?status=in_transit&limit=1").await? {
        Some(delivery) => Some(delivery),
        None => first("/deliveries?status=assigned&limit=1").await?,
    };
    let Some(delivery) = delivery else {
        return Ok(None);
    };
    let Delivery { order_id, .. } = delivery;
    let order = authorized::get(&format!("/orders/{order_id}")).await?;
    Ok(Some((delivery, order)))
}
