//! The promotions of every period, and their deletion.

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::admin::promotions::{PAGE_SIZE, PromotionCounts, PromotionPage, Tab};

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
