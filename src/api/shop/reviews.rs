//! Ratings of a product.

use serde::Serialize;

use crate::api::{
    ApiError, authorized, client,
    save::{self, SaveError},
};
use crate::data::models::Reviews;

/// The average and the number of each rating. With `personal`, the token is sent
/// so that the client's own rating comes back too.
pub async fn list(product_id: i64, personal: bool) -> Result<Reviews, ApiError> {
    let path = format!("/products/{product_id}/reviews?limit=1");
    match personal {
        // The public ratings are better than none if the session ended.
        true => match authorized::get(&path).await {
            Ok(reviews) => Ok(reviews),
            Err(_) => client::get(&path).await,
        },
        false => client::get(&path).await,
    }
}

#[derive(Serialize)]
struct Rating {
    rating: u8,
}

/// Creates or replaces the client's rating, from 1 to 5.
pub async fn rate(product_id: i64, rating: u8) -> Result<(), SaveError> {
    let path = format!("/products/{product_id}/review");
    save::put(&path, &Rating { rating }).await?;
    Ok(())
}
