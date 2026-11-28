//! Categories and size of the catalogue.

use serde::Deserialize;

use super::{ApiError, client};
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
