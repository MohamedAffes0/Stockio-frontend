//! The coupons of every period, and their deletion.

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::admin::{
    coupon_form::CouponInput,
    coupons::{CouponCounts, CouponPage, CouponRow, PAGE_SIZE, Tab},
};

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

/// `None` if there is no such coupon.
pub async fn find(id: i64) -> Result<Option<CouponRow>, ApiError> {
    authorized::get_optional(&format!("/coupons/{id}")).await
}

/// Creates the coupon, or replaces `id`.
pub async fn save(id: Option<i64>, input: &CouponInput) -> Result<(), SaveError> {
    match id {
        Some(id) => save::put(&format!("/coupons/{id}"), input).await?,
        None => save::post("/coupons", input).await?,
    };
    Ok(())
}
