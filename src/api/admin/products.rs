//! The catalogue, with the stocks, for an admin.

use crate::api::{ApiError, authorized};
use crate::data::admin::products::{Counts, Filter, ProductPage};

pub async fn page(filter: Filter) -> Result<ProductPage, ApiError> {
    authorized::get(&format!("/products?{}", filter.query())).await
}

pub async fn counts() -> Result<Counts, ApiError> {
    authorized::get("/products/counts").await
}
