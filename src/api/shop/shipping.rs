//! What the shop charges for shipping.

use crate::api::{ApiError, client};
use crate::data::models::Shipping;

pub async fn terms() -> Result<Shipping, ApiError> {
    client::get("/shipping").await
}
