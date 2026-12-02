//! The day of a carrier: what is left to deliver and what is done.

use serde::{Deserialize, Serialize};

use crate::{
    api::{
        ApiError, authorized,
        save::{self, SaveError},
    },
    data::carrier_tour::Stop,
};

#[derive(Deserialize)]
struct List {
    items: Vec<Stop>,
}

/// Assigned and in transit, then the ones that ended: the caller keeps today's.
pub async fn load() -> Result<(Vec<Stop>, Vec<Stop>), ApiError> {
    let todo: List = authorized::get("/deliveries?state=in_progress&limit=100").await?;
    let ended: List = authorized::get("/deliveries?state=finished&limit=100").await?;
    Ok((todo.items, ended.items))
}

#[derive(Serialize)]
struct Progress {
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    delay_reason: Option<&'static str>,
}

/// Starts (`in_transit`) or ends (`delivered`) a delivery.
pub async fn progress(id: i64, status: &'static str) -> Result<(), SaveError> {
    let body = Progress {
        status,
        delay_reason: None,
    };
    save::put(&format!("/deliveries/{id}/status"), &body).await?;
    Ok(())
}

/// Ends a delivery on the road with the reason of its failure (required) or of
/// its delay (`delivered` and late).
pub async fn end(id: i64, status: &'static str, reason: &'static str) -> Result<(), SaveError> {
    let body = Progress {
        status,
        delay_reason: Some(reason),
    };
    save::put(&format!("/deliveries/{id}/status"), &body).await?;
    Ok(())
}

/// One delivery of the carrier, `None` when it is not theirs.
pub async fn one(id: i64) -> Result<Option<Stop>, ApiError> {
    authorized::get_optional(&format!("/deliveries/{id}")).await
}
