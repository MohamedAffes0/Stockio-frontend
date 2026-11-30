//! Alerts raised by the ML service, followed up by an admin.

use crate::api::{ApiError, authorized, save};
use crate::data::admin::{
    alert::{Alert, AlertPage},
    alert_filter::{Filter, PAGE_SIZE},
};

pub use crate::api::save::SaveError;

/// The most severe, then most recent, open alert of a type.
pub async fn first(alert_type: &str) -> Result<Option<Alert>, ApiError> {
    let url = format!("/alerts?type={alert_type}&limit=1");
    let alerts: AlertPage = authorized::get(&url).await?;
    Ok(alerts.items.into_iter().next())
}

pub async fn page(filter: Filter) -> Result<AlertPage, ApiError> {
    authorized::get(&format!("/alerts?{}", filter.query(PAGE_SIZE))).await
}

/// How many alerts match, whatever the page.
pub async fn count(filter: Filter) -> Result<i64, ApiError> {
    let first = Filter { page: 0, ..filter };
    let alerts: AlertPage = authorized::get(&format!("/alerts?{}", first.query(1))).await?;
    Ok(alerts.total)
}

pub async fn resolve(id: i64) -> Result<(), SaveError> {
    save::put(&format!("/alerts/{id}/resolve"), &()).await?;
    Ok(())
}

/// Starts the computation of the stock alerts, in the background.
pub async fn recompute() -> Result<(), SaveError> {
    save::post("/alerts/refresh", &()).await?;
    Ok(())
}
