//! Reading and saving one product, for an admin.

use serde::{Deserialize, Serialize};

use super::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::{product_form::ProductInput, product_sheet::ProductSheet};

/// `None` if there is no such product.
pub async fn find(id: i64) -> Result<Option<ProductSheet>, ApiError> {
    authorized::get_optional(&format!("/products/{id}")).await
}

pub async fn create(input: &ProductInput) -> Result<ProductSheet, SaveError> {
    Ok(save::post("/products", input).await?.json().await?)
}

pub async fn update(id: i64, input: &ProductInput) -> Result<ProductSheet, SaveError> {
    let path = format!("/products/{id}");
    Ok(save::put(&path, input).await?.json().await?)
}

#[derive(Serialize)]
struct Change {
    change: i32,
}

#[derive(Deserialize)]
struct Stocked {
    stock_quantity: i32,
}

/// Adds or removes units, and gives the stock after it.
pub async fn change_stock(id: i64, change: i32) -> Result<i32, SaveError> {
    let path = format!("/products/{id}/stock");
    let response = save::post(&path, &Change { change }).await?;
    Ok(response.json::<Stocked>().await?.stock_quantity)
}
