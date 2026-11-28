//! Suggestions: personal for a connected client.

use futures_util::future::join_all;
use serde::Deserialize;

use super::{ApiError, authorized, client, products};
use crate::data::models::Recommendation;

#[derive(Deserialize)]
struct Recommendations {
    items: Vec<Recommendation>,
}

/// Empty when the ML service does not answer. With `personal`, the token is sent
/// so that the backend uses the client's history, cart and consented profile.
pub async fn suggestions(count: usize, personal: bool) -> Result<Vec<Recommendation>, ApiError> {
    let path = format!("/recommendations?k={count}");
    let list: Recommendations = match personal {
        // A visitor's suggestions are better than none if the session ended.
        true => match authorized::get(&path).await {
            Ok(list) => list,
            Err(_) => client::get(&path).await?,
        },
        false => client::get(&path).await?,
    };
    Ok(join_all(list.items.into_iter().map(|item| async move {
        Recommendation {
            product: products::with_rating(item.product).await,
            already_bought: item.already_bought,
        }
    }))
    .await)
}
