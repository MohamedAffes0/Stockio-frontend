//! Every order of the shop, for an admin.

use crate::api::{ApiError, authorized};
use crate::data::admin::orders::{Counts, OrderPage, PAGE_SIZE, Status};

/// One page of orders, most recent first; `page` from 0.
pub async fn page(status: Option<Status>, page: i64) -> Result<OrderPage, ApiError> {
    let mut path = format!("/orders?limit={PAGE_SIZE}&offset={}", page * PAGE_SIZE);
    if let Some(status) = status {
        path.push_str(&format!("&status={}", status.value()));
    }
    authorized::get(&path).await
}

pub async fn counts() -> Result<Counts, ApiError> {
    authorized::get("/orders/counts").await
}
