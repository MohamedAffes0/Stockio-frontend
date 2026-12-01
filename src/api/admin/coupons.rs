//! The coupons of every period, and their deletion.

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::admin::coupons::{CouponCounts, CouponPage, PAGE_SIZE, Tab};

/// One page of the coupons of a tab, latest start first.
pub async fn page(tab: Tab, page: i64) -> Result<CouponPage, ApiError> {
    let offset = page * PAGE_SIZE;
    authorized::get(&format!(
        "/coupons?tab={}&limit={PAGE_SIZE}&offset={offset}",
        tab.query()
    ))
    .await
}

pub async fn counts() -> Result<CouponCounts, ApiError> {
    authorized::get("/coupons/counts").await
}

pub async fn delete(id: i64) -> Result<(), SaveError> {
    save::delete(&format!("/coupons/{id}")).await?;
    Ok(())
}
