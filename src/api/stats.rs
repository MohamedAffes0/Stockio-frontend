//! Figures of the shop, for an admin.

use super::{ApiError, authorized};
use crate::data::{dashboard::Overview, models::CurrentState, period::Period};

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
