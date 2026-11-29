//! Figures of the shop, for an admin.

use serde::Deserialize;

use super::{ApiError, authorized};
use crate::data::models::CurrentState;

#[derive(Deserialize)]
struct Overview {
    current: CurrentState,
}

/// What waits right now.
pub async fn current_state() -> Result<CurrentState, ApiError> {
    let overview: Overview = authorized::get("/stats/overview").await?;
    Ok(overview.current)
}
