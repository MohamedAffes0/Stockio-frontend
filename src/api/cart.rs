//! The cart of the connected client.

use serde::{Deserialize, Serialize};

use super::{
    ApiError, authorized,
    save::{self, SaveError},
};

#[derive(Deserialize)]
struct Cart {
    items: Vec<Line>,
    /// Amount of the available items, promotions applied.
    total: String,
}

#[derive(Deserialize)]
struct Line {
    product_id: i64,
    quantity: i32,
}

#[derive(Serialize)]
struct Quantity {
    quantity: i32,
}

/// What the header says about the cart.
#[derive(Clone)]
pub struct Summary {
    pub units: i32,
    pub total: String,
}

pub async fn summary() -> Result<Summary, ApiError> {
    let cart: Cart = authorized::get("/cart").await?;
    Ok(Summary {
        units: cart.items.iter().map(|line| line.quantity).sum(),
        total: cart.total,
    })
}

/// Adds units to those already in the cart: the backend only sets a quantity.
pub async fn add(product_id: i64, units: i32) -> Result<(), SaveError> {
    let response = save::accepted(authorized::fetch("/cart").await?)?;
    let cart: Cart = response.json().await?;
    let held = cart
        .items
        .iter()
        .find(|line| line.product_id == product_id)
        .map_or(0, |line| line.quantity);
    let quantity = Quantity {
        quantity: held + units,
    };
    save::put(&format!("/cart/items/{product_id}"), &quantity).await?;
    Ok(())
}
