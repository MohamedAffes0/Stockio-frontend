//! Stock of the products, for an admin.

use serde::Serialize;

use crate::api::save::{self, SaveError};

#[derive(Serialize)]
struct Change {
    change: i64,
}

/// Receives `units` of a product.
pub async fn add(product_id: i64, units: i64) -> Result<(), SaveError> {
    let path = format!("/products/{product_id}/stock");
    save::post(&path, &Change { change: units }).await?;
    Ok(())
}
