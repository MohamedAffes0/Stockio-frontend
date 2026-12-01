//! The promotions of every period, and their deletion.

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::admin::{
    promotion_form::PromotionInput,
    promotions::{PAGE_SIZE, PromotionCounts, PromotionPage, PromotionRow, Tab},
};

/// One page of the promotions of a tab, latest start first.
pub async fn page(tab: Tab, page: i64) -> Result<PromotionPage, ApiError> {
    let offset = page * PAGE_SIZE;
    authorized::get(&format!(
        "/promotions?state={}&limit={PAGE_SIZE}&offset={offset}",
        tab.state()
    ))
    .await
}

pub async fn counts() -> Result<PromotionCounts, ApiError> {
    authorized::get("/promotions/counts").await
}

pub async fn delete(id: i64) -> Result<(), SaveError> {
    save::delete(&format!("/promotions/{id}")).await?;
    Ok(())
}

/// `None` if there is no such promotion.
pub async fn find(id: i64) -> Result<Option<PromotionRow>, ApiError> {
    authorized::get_optional(&format!("/promotions/{id}")).await
}

/// Creates the promotion, or replaces `id`.
pub async fn save(id: Option<i64>, input: &PromotionInput) -> Result<(), SaveError> {
    match id {
        Some(id) => save::put(&format!("/promotions/{id}"), input).await?,
        None => save::post("/promotions", input).await?,
    };
    Ok(())
}
