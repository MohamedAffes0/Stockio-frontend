//! An order as the backend returns it.

use serde::Deserialize;

#[derive(Deserialize)]
pub struct PlacedOrder {
    pub id: i64,
}
