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

/// Orders placed during the period, by status.
#[derive(Clone, Deserialize)]
pub struct OrderFigures {
    pub total: i64,
    pub pending: i64,
    pub confirmed: i64,
    pub shipped: i64,
    pub delivered: i64,
    pub cancelled: i64,
    pub returned: i64,
    /// Total of the orders neither cancelled nor returned.
    pub sales: String,
    pub average_order: Option<String>,
}

#[derive(Clone, Deserialize)]
pub struct DailySales {
    /// `YYYY-MM-DD`.
    pub day: String,
    pub orders: i64,
    pub sales: String,
}

#[derive(Clone, Deserialize)]
pub struct ProductSales {
    pub sku: String,
    pub name: String,
    pub units: i64,
    pub sales: String,
}

#[derive(Clone, Deserialize)]
pub struct Alert {
    /// `stockout_risk`, `overstock` or `delivery_delay_risk`.
    pub alert_type: String,
    pub entity_id: i64,
    /// `None` for a delivery.
    pub entity_name: Option<String>,
    /// `info`, `warning` or `critical`.
    pub severity: String,
    pub message: String,
}

#[derive(Clone, Deserialize)]
pub struct ForecastStatus {
    /// A forecast or alert job is running.
    pub running: bool,
    pub model: Option<String>,
    /// `YYYY-MM-DD`.
    pub forecast_to: Option<String>,
}
