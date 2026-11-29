//! Open alerts raised by the ML service, for an admin.

use serde::Deserialize;

use super::{ApiError, authorized};
use crate::data::dashboard::Alert;

#[derive(Deserialize)]
struct Alerts {
    items: Vec<Alert>,
}

/// The most severe, then most recent, open alert of a type.
pub async fn first(alert_type: &str) -> Result<Option<Alert>, ApiError> {
    let url = format!("/alerts?type={alert_type}&limit=1");
    let alerts: Alerts = authorized::get(&url).await?;
    Ok(alerts.items.into_iter().next())
}
