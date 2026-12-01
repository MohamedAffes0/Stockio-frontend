//! Listing the carriers, and adding one.

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::admin::carriers::{CarrierCounts, CarrierRow, Filter, NewCarrier};

pub async fn list(filter: Filter) -> Result<Vec<CarrierRow>, ApiError> {
    authorized::get(&format!("/carriers?{}", filter.query())).await
}

pub async fn counts() -> Result<CarrierCounts, ApiError> {
    authorized::get("/carriers/counts").await
}

pub async fn create(carrier: &NewCarrier) -> Result<(), SaveError> {
    save::post("/users", carrier).await?;
    Ok(())
}
