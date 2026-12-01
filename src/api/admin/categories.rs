//! The categories with their product count, and their changes.

use web_sys::{File, FormData};

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::models::Category;

pub async fn list() -> Result<Vec<Category>, ApiError> {
    authorized::get("/categories").await
}

/// Creates the category, or renames `id`. Without a file, an existing icon is
/// kept.
pub async fn save(id: Option<i32>, name: &str, icon: Option<&File>) -> Result<(), SaveError> {
    let unavailable = |_| SaveError::Unavailable;
    let form = FormData::new().map_err(unavailable)?;
    form.append_with_str("name", name).map_err(unavailable)?;
    if let Some(file) = icon {
        form.append_with_blob_and_filename("icon", file, &file.name())
            .map_err(unavailable)?;
    }
    let response = match id {
        Some(id) => authorized::put_form(&format!("/categories/{id}"), &form).await?,
        None => authorized::post_form("/categories", &form).await?,
    };
    save::accepted(response)?;
    Ok(())
}

pub async fn delete(id: i32) -> Result<(), SaveError> {
    save::delete(&format!("/categories/{id}")).await?;
    Ok(())
}
