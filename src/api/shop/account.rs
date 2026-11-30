//! The orders, coupons and delivery of the connected client.

use serde::{Deserialize, de::DeserializeOwned};

use crate::api::{ApiError, authorized};
use crate::data::models::{Coupon, Delivery, Order};

#[derive(Deserialize)]
struct List<T> {
    items: Vec<T>,
}

async fn first<T: DeserializeOwned>(path: &str) -> Result<Option<T>, ApiError> {
    let list: List<T> = authorized::get(path).await?;
    Ok(list.items.into_iter().next())
}

#[derive(Deserialize)]
struct Total {
    total: u64,
}

async fn total(path: &str) -> Result<u64, ApiError> {
    Ok(authorized::get::<Total>(path).await?.total)
}

/// Every order of the client, whatever its status.
pub async fn order_count() -> Result<u64, ApiError> {
    total("/orders?limit=1").await
}

/// Coupons the client can still use.
pub async fn coupon_count() -> Result<u64, ApiError> {
    total("/coupons?limit=1").await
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
