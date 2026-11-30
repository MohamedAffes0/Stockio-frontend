//! Figures of the shop, for an admin.

use serde::Deserialize;

use crate::api::{ApiError, authorized};
use crate::data::{
    admin::{
        dashboard::{DailySales, Overview, ProductSales},
        period::Period,
    },
    models::CurrentState,
};

#[derive(Deserialize)]
struct Items<T> {
    items: Vec<T>,
}

fn query(period: Period) -> String {
    format!("from={}&to={}", period.from.iso(), period.to.iso())
}

pub async fn overview(period: Period) -> Result<Overview, ApiError> {
    authorized::get(&format!("/stats/overview?{}", query(period))).await
}

/// What waits right now.
pub async fn current_state() -> Result<CurrentState, ApiError> {
    let overview: Overview = authorized::get("/stats/overview").await?;
    Ok(overview.current)
}

/// Every day of the period, in order.
pub async fn daily_sales(period: Period) -> Result<Vec<DailySales>, ApiError> {
    let url = format!("/stats/sales?{}", query(period));
    Ok(authorized::get::<Items<DailySales>>(&url).await?.items)
}

/// Highest sales first.
pub async fn top_products(period: Period) -> Result<Vec<ProductSales>, ApiError> {
    let url = format!("/stats/top-products?{}&limit=5", query(period));
    Ok(authorized::get::<Items<ProductSales>>(&url).await?.items)
}
