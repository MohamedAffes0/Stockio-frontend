//! Listing, loading and saving users.

use crate::{
    api::{
        ApiError, authorized,
        save::{self, SaveError},
    },
    data::admin::users::{CreateUser, UpdateUser, UserCounts, UserDetail, UserFilter, UserList},
};

pub async fn list(filter: UserFilter) -> Result<UserList, ApiError> {
    authorized::get(&format!("/users?{}", filter.query())).await
}

pub async fn counts() -> Result<UserCounts, ApiError> {
    authorized::get("/users/counts").await
}

/// `None` if there is no such user.
pub async fn find(id: i64) -> Result<Option<UserDetail>, ApiError> {
    authorized::get_optional(&format!("/users/{id}")).await
}

pub async fn create(body: &CreateUser) -> Result<(), SaveError> {
    save::post("/users", body).await?;
    Ok(())
}

pub async fn update(id: i64, body: &UpdateUser) -> Result<(), SaveError> {
    save::put(&format!("/users/{id}"), body).await?;
    Ok(())
}
