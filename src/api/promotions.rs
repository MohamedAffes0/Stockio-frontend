//! Products with a running promotion.

use futures_util::future::{join_all, try_join_all};
use serde::Deserialize;

use super::{ApiError, client, products};
use crate::data::models::Product;

#[derive(Deserialize)]
struct Promotions {
    items: Vec<Promotion>,
}

#[derive(Deserialize)]
struct Promotion {
    product_id: i64,
}

/// The `count` products whose promotion started last.
pub async fn products(count: usize) -> Result<Vec<Product>, ApiError> {
    // Several promotions may overlap on one product, hence the margin.
    let list: Promotions = client::get("/promotions?running=true&limit=20").await?;
    let mut ids = Vec::new();
    for promotion in list.items {
        if ids.len() < count && !ids.contains(&promotion.product_id) {
            ids.push(promotion.product_id);
        }
    }
    // A promotion has no image or brand: they come from the product.
    let found = try_join_all(ids.into_iter().map(products::find)).await?;
    Ok(join_all(found.into_iter().map(products::with_rating)).await)
}
