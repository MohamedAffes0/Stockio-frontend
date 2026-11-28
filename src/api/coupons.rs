//! Coupons of the connected client.

use serde::Deserialize;

use super::{ApiError, authorized};
use crate::data::models::Coupon;

#[derive(Deserialize)]
struct Coupons {
    items: Vec<Coupon>,
}

/// The coupon of this code, if the client can use it. The backend only lists the
/// usable ones; the minimum amount is checked by the caller, and everything
/// again when ordering.
pub async fn find(code: &str) -> Result<Option<Coupon>, ApiError> {
    let list: Coupons = authorized::get("/coupons?limit=100").await?;
    Ok(list
        .items
        .into_iter()
        .find(|coupon| coupon.code.eq_ignore_ascii_case(code)))
}
