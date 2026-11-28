//! Suggestions for a visitor.

use futures_util::future::join_all;
use serde::Deserialize;

use super::{ApiError, client, products};
use crate::data::models::Recommendation;

#[derive(Deserialize)]
struct Recommendations {
    items: Vec<Recommendation>,
}

/// Empty when the ML service does not answer.
pub async fn suggestions(count: usize) -> Result<Vec<Recommendation>, ApiError> {
    let list: Recommendations = client::get(&format!("/recommendations?k={count}")).await?;
    Ok(join_all(list.items.into_iter().map(|item| async move {
        Recommendation {
            product: products::with_rating(item.product).await,
        }
    }))
    .await)
}
