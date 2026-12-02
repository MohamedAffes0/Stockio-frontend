//! The deliveries a carrier has finished.

use serde::Deserialize;

use crate::{
    api::{ApiError, authorized},
    data::carrier_history::Finished,
};

/// Most the backend sends in one page.
const LIMIT: u32 = 100;

#[derive(Deserialize)]
struct List {
    items: Vec<Finished>,
}

/// Delivered and failed ones, the most recent first; `status` keeps one kind.
pub async fn finished(status: Option<&str>) -> Result<Vec<Finished>, ApiError> {
    let status = status.map_or_else(String::new, |status| format!("&status={status}"));
    let list: List =
        authorized::get(&format!("/deliveries?state=finished&limit={LIMIT}{status}")).await?;
    Ok(list.items)
}
