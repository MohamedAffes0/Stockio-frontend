//! Categories and size of the catalogue.

use serde::Deserialize;

use crate::api::{ApiError, client};
use crate::data::models::Category;

pub async fn categories() -> Result<Vec<Category>, ApiError> {
    client::get("/categories").await
}

#[derive(Deserialize)]
struct Total {
    total: u64,
}

/// Number of products on sale.
pub async fn product_count() -> Result<u64, ApiError> {
    Ok(client::get::<Total>("/products?limit=1").await?.total)
}

/// Number of products on sale in one category.
pub async fn category_count(id: i32) -> Result<u64, ApiError> {
    let path = format!("/products?limit=1&category_id={id}");
    Ok(client::get::<Total>(&path).await?.total)
}
