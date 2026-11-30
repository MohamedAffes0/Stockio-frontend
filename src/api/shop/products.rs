//! Products and their ratings.

use futures_util::future::join_all;
use leptos_router::location::Url;
use serde::Deserialize;

use crate::api::{ApiError, client};
use crate::data::models::{Product, Rating};

pub async fn find(id: i64) -> Result<Product, ApiError> {
    client::get(&format!("/products/{id}")).await
}

/// `None` if the product does not exist or is not sold any more.
pub async fn find_optional(id: i64) -> Result<Option<Product>, ApiError> {
    client::get_optional(&format!("/products/{id}")).await
}

/// Some of the products matching a filter, and how many match it in all.
#[derive(Deserialize)]
pub struct Page {
    pub items: Vec<Product>,
    pub total: u64,
}

pub async fn page(
    category_id: Option<i32>,
    search: Option<&str>,
    offset: usize,
    limit: usize,
) -> Result<Page, ApiError> {
    let mut path = format!("/products?limit={limit}&offset={offset}");
    if let Some(id) = category_id {
        path.push_str(&format!("&category_id={id}"));
    }
    if let Some(text) = search {
        path.push_str(&format!("&q={}", Url::escape(text)));
    }
    let mut page: Page = client::get(&path).await?;
    page.items = join_all(page.items.into_iter().map(with_rating)).await;
    Ok(page)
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
