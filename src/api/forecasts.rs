//! State of the demand forecasts, and their computation, for an admin.

use super::{ApiError, authorized};
use crate::data::dashboard::ForecastStatus;

pub async fn status() -> Result<ForecastStatus, ApiError> {
    authorized::get("/forecasts/status").await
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
