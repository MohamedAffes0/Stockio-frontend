//! Coupons of the connected client.

use serde::Deserialize;

use crate::api::{ApiError, authorized};
use crate::data::models::Coupon;

#[derive(Deserialize)]
struct Coupons {
    items: Vec<Coupon>,
}

/// The coupons the client can use: the backend lists no other to a client.
pub async fn usable() -> Result<Vec<Coupon>, ApiError> {
    let list: Coupons = authorized::get("/coupons?limit=100").await?;
    Ok(list.items)
}

/// The coupon of this code, if the client can use it. The minimum amount is
/// checked by the caller, and everything again when ordering.
pub async fn find(code: &str) -> Result<Option<Coupon>, ApiError> {
    Ok(usable()
        .await?
        .into_iter()
        .find(|coupon| coupon.code.eq_ignore_ascii_case(code)))
}
