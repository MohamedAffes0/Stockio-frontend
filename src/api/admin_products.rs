//! The catalogue, with the stocks, for an admin.

use super::{ApiError, authorized};
use crate::data::admin_products::{self, ProductPage};

pub async fn page(page: i64) -> Result<ProductPage, ApiError> {
    authorized::get(&format!("/products?{}", admin_products::query(page))).await
}
