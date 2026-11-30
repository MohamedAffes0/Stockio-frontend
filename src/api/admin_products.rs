//! The catalogue, with the stocks, for an admin.

use super::{ApiError, authorized};
use crate::data::admin_products::{Counts, Filter, ProductPage};

pub async fn page(filter: Filter) -> Result<ProductPage, ApiError> {
    authorized::get(&format!("/products?{}", filter.query())).await
}

pub async fn counts() -> Result<Counts, ApiError> {
    authorized::get("/products/counts").await
}
