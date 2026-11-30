//! Coupon targeting by the ML service, and campaigns, for an admin.

use serde::Deserialize;

use crate::api::{ApiError, authorized, save};
use crate::data::admin::targeting::{CampaignInput, Candidates, MAX_CANDIDATES, Offer};

pub use crate::api::save::SaveError;

/// The most responsive clients for this offer.
pub async fn candidates(offer: Offer) -> Result<Candidates, ApiError> {
    authorized::get(&format!(
        "/coupons/candidates?k={MAX_CANDIDATES}&discount_percent={}&min_order_amount={}",
        offer.discount, offer.minimum
    ))
    .await
}

#[derive(Deserialize)]
struct Created {
    created: usize,
}

/// Creates one personal coupon per client, all or none. Returns how many.
pub async fn create(campaign: &CampaignInput) -> Result<usize, SaveError> {
    let response = save::post("/coupons/campaigns", campaign).await?;
    let answer: Created = response.json().await?;
    Ok(answer.created)
}
