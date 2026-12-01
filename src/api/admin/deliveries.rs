//! Following the deliveries.

use crate::api::{ApiError, authorized};
use crate::data::admin::{
    deliveries::{DeliveryCounts, DeliveryPage, PAGE_SIZE, Tab},
    orders::OrderPage,
};

/// One page of the deliveries of a tab other than [`Tab::ToAssign`].
pub async fn page(tab: Tab, page: i64) -> Result<DeliveryPage, ApiError> {
    let filter = match tab {
        Tab::InProgress | Tab::ToAssign => "state=in_progress",
        Tab::DeliveredToday => "state=delivered_today",
        Tab::Failed => "status=failed",
    };
    let offset = page * PAGE_SIZE;
    authorized::get(&format!(
        "/deliveries?{filter}&limit={PAGE_SIZE}&offset={offset}"
    ))
    .await
}

/// The confirmed orders without a carrier, most recent first.
pub async fn waiting(page: i64, size: i64) -> Result<OrderPage, ApiError> {
    let offset = page * size;
    authorized::get(&format!(
        "/orders?to_assign=true&limit={size}&offset={offset}"
    ))
    .await
}

pub async fn counts() -> Result<DeliveryCounts, ApiError> {
    authorized::get("/deliveries/counts").await
}
