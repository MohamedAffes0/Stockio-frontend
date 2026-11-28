//! Products and their ratings.

use serde::Deserialize;

use super::{ApiError, client};
use crate::data::models::{Product, Rating};

pub async fn find(id: i64) -> Result<Product, ApiError> {
    client::get(&format!("/products/{id}")).await
}

/// `None` if the product does not exist or is not sold any more.
pub async fn find_optional(id: i64) -> Result<Option<Product>, ApiError> {
    client::get_optional(&format!("/products/{id}")).await
}

#[derive(Deserialize)]
struct Reviews {
    average: Option<f64>,
    total: u32,
}

/// Product responses carry no rating: it comes from the reviews. A card is still
/// shown without it if this call fails.
pub async fn with_rating(mut product: Product) -> Product {
    let path = format!("/products/{}/reviews?limit=1", product.id);
    product.rating = client::get::<Reviews>(&path)
        .await
        .ok()
        .and_then(|reviews| {
            Some(Rating {
                average: reviews.average?,
                count: reviews.total,
            })
        });
    product
}
