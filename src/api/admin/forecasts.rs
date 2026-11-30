//! Demand forecasts and their computation, for an admin.

use serde::Deserialize;

use crate::api::{ApiError, authorized};
use crate::data::admin::{
    dashboard::ForecastStatus,
    forecast::{DailyForecast, Filter, ForecastList, Stocked},
};

pub async fn status() -> Result<ForecastStatus, ApiError> {
    authorized::get("/forecasts/status").await
}

/// Demand per product over the next 28 days.
pub async fn page(filter: Filter) -> Result<ForecastList, ApiError> {
    authorized::get(&format!("/forecasts?{}", filter.query())).await
}

#[derive(Deserialize)]
struct Daily {
    items: Vec<DailyForecast>,
}

/// A product with its stock, and its forecast day by day.
pub async fn curve(product_id: i64) -> Result<(Stocked, Vec<DailyForecast>), ApiError> {
    let product = authorized::get(&format!("/products/{product_id}")).await?;
    let url = format!("/products/{product_id}/forecast");
    let daily: Daily = authorized::get(&url).await?;
    Ok((product, daily.items))
}

pub enum Refresh {
    Started,
    /// A job is already running.
    Busy,
    Failed,
}

/// Asks the ML service for new forecasts.
pub async fn refresh() -> Refresh {
    match authorized::post("/forecasts/refresh", &()).await {
        Ok(Some(response)) if response.status() == 202 => Refresh::Started,
        Ok(Some(response)) if response.status() == 409 => Refresh::Busy,
        _ => Refresh::Failed,
    }
}
