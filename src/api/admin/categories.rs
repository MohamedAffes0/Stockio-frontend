//! The categories with their product count, and their changes.

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::models::Category;

pub async fn list() -> Result<Vec<Category>, ApiError> {
    authorized::get("/categories").await
}

pub async fn delete(id: i32) -> Result<(), SaveError> {
    save::delete(&format!("/categories/{id}")).await?;
    Ok(())
}
