//! Photos of a product, for an admin.

use web_sys::{File, FormData};

use crate::api::{
    authorized,
    save::{self, SaveError},
};

/// Sends the files, and gives every image of the product.
pub async fn upload(product_id: i64, files: &[File]) -> Result<Vec<String>, SaveError> {
    let path = format!("/products/{product_id}/images");
    let form = FormData::new().map_err(|_| SaveError::Unavailable)?;
    for file in files {
        form.append_with_blob_and_filename("images", file, &file.name())
            .map_err(|_| SaveError::Unavailable)?;
    }
    let response = save::accepted(authorized::post_form(&path, &form).await?)?;
    Ok(response.json().await?)
}

/// `url` is the image as the product lists it.
pub async fn delete(product_id: i64, url: &str) -> Result<(), SaveError> {
    let file = url.rsplit('/').next().unwrap_or(url);
    save::delete(&format!("/products/{product_id}/images/{file}")).await?;
    Ok(())
}
