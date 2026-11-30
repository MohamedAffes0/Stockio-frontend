//! Coupon targeting by the ML service, for an admin.

use super::{ApiError, authorized};
use crate::data::targeting::{Candidates, MAX_CANDIDATES, Offer};

/// The most responsive clients for this offer.
pub async fn candidates(offer: Offer) -> Result<Candidates, ApiError> {
    authorized::get(&format!(
        "/coupons/candidates?k={MAX_CANDIDATES}&discount_percent={}&min_order_amount={}",
        offer.discount, offer.minimum
    ))
    .await
}
