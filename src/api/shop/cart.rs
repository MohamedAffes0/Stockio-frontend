//! The cart of the connected client.

use serde::Serialize;

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::shop::cart::Cart;

#[derive(Serialize)]
struct Quantity {
    quantity: i32,
}

pub async fn get() -> Result<Cart, ApiError> {
    authorized::get("/cart").await
}

/// Sets the quantity of a product and returns the whole cart.
pub async fn set_quantity(product_id: i64, quantity: i32) -> Result<Cart, SaveError> {
    let path = format!("/cart/items/{product_id}");
    let response = save::put(&path, &Quantity { quantity }).await?;
    Ok(response.json().await?)
}

/// The backend answers without the cart: read it again afterwards.
pub async fn remove(product_id: i64) -> Result<(), SaveError> {
    save::delete(&format!("/cart/items/{product_id}")).await?;
    Ok(())
}

/// Adds units to those already in the cart: the backend only sets a quantity.
pub async fn add(product_id: i64, units: i32) -> Result<(), SaveError> {
    let response = save::accepted(authorized::fetch("/cart").await?)?;
    let cart: Cart = response.json().await?;
    let held = cart
        .items
        .iter()
        .find(|item| item.product_id == product_id)
        .map_or(0, |item| item.quantity);
    set_quantity(product_id, held + units).await?;
    Ok(())
}
