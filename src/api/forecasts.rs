//! Demand forecasts and their computation, for an admin.

use super::{ApiError, authorized};
use crate::data::{
    dashboard::ForecastStatus,
    forecast::{Filter, ForecastList},
};

pub async fn status() -> Result<ForecastStatus, ApiError> {
    authorized::get("/forecasts/status").await
}

/// Demand per product over the next 28 days.
pub async fn page(filter: Filter) -> Result<ForecastList, ApiError> {
    authorized::get(&format!("/forecasts?{}", filter.query())).await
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
