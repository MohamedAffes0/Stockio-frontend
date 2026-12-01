//! Listing the users and counting them by role.

use crate::{
    api::{ApiError, authorized},
    data::admin::users::{UserCounts, UserFilter, UserList},
};

pub async fn list(filter: UserFilter) -> Result<UserList, ApiError> {
    authorized::get(&format!("/users?{}", filter.query())).await
}

pub async fn counts() -> Result<UserCounts, ApiError> {
    authorized::get("/users/counts").await
}
