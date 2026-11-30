//! Products with a running promotion.

use std::collections::HashSet;

use futures_util::future::{join_all, try_join_all};
use serde::Deserialize;

use crate::api::{ApiError, client, shop::products};
use crate::data::models::Product;

#[derive(Deserialize)]
struct Promotions {
    items: Vec<Promotion>,
    total: usize,
}

#[derive(Deserialize)]
struct Promotion {
    product_id: i64,
    discount_percent: String,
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

/// Every product with a running promotion, biggest discount first.
pub async fn running_ids() -> Result<Vec<i64>, ApiError> {
    // The largest page of the backend.
    const PAGE: usize = 100;
    let mut running = Vec::new();
    loop {
        let path = format!(
            "/promotions?running=true&limit={PAGE}&offset={}",
            running.len()
        );
        let list: Promotions = client::get(&path).await?;
        let read = list.items.len();
        running.extend(list.items);
        if read == 0 || running.len() >= list.total {
            break;
        }
    }
    let percent = |promotion: &Promotion| promotion.discount_percent.parse().unwrap_or(0.0_f64);
    running.sort_by(|a, b| percent(b).total_cmp(&percent(a)));
    // Several promotions may overlap on one product: it is listed once.
    let mut seen = HashSet::new();
    Ok(running
        .into_iter()
        .map(|promotion| promotion.product_id)
        .filter(|id| seen.insert(*id))
        .collect())
}

/// The products among `ids` still on sale, with their rating, in this order.
pub async fn on_sale(ids: &[i64]) -> Result<Vec<Product>, ApiError> {
    let found = try_join_all(ids.iter().map(|id| products::find_optional(*id))).await?;
    Ok(join_all(found.into_iter().flatten().map(products::with_rating)).await)
}
