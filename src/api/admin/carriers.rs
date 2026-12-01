//! Listing the carriers.

use crate::api::{ApiError, authorized};
use crate::data::admin::carriers::{CarrierCounts, CarrierRow, Filter};

pub async fn list(filter: Filter) -> Result<Vec<CarrierRow>, ApiError> {
    authorized::get(&format!("/carriers?{}", filter.query())).await
}

pub async fn counts() -> Result<CarrierCounts, ApiError> {
    authorized::get("/carriers/counts").await
}
