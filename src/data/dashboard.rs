//! Shapes of the figures read by the dashboard.

use serde::Deserialize;

use super::models::CurrentState;

#[derive(Clone, Deserialize)]
pub struct Overview {
    pub orders: OrderFigures,
    /// Client accounts created during the period.
    pub new_clients: i64,
    pub current: CurrentState,
}

/// Orders placed during the period.
#[derive(Clone, Deserialize)]
pub struct OrderFigures {
    pub total: i64,
    /// Total of the orders neither cancelled nor returned.
    pub sales: String,
    pub average_order: Option<String>,
}
