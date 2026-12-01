//! Every order of the shop, for an admin.

use serde::Serialize;

use crate::api::{
    ApiError, authorized,
    save::{self, SaveError},
};
use crate::data::admin::{
    order_detail::OrderSheet,
    orders::{Counts, OrderPage, PAGE_SIZE, Status},
};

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

/// One order with its items and its delivery, `None` if there is none.
pub async fn find(id: i64) -> Result<Option<OrderSheet>, ApiError> {
    authorized::get_optional(&format!("/orders/{id}")).await
}

#[derive(Serialize)]
struct NewStatus {
    status: &'static str,
}

/// Confirms a pending order.
pub async fn confirm(id: i64) -> Result<(), SaveError> {
    let body = NewStatus {
        status: Status::Confirmed.value(),
    };
    save::put(&format!("/orders/{id}/status"), &body).await?;
    Ok(())
}
