//! Alerts raised by the ML service, and what they are about.

use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Alert {
    pub id: i64,
    /// `stockout_risk`, `overstock`, `delivery_delay_risk` or `churn_risk`.
    pub alert_type: String,
    pub entity_id: i64,
    /// `None` for a delivery.
    pub entity_name: Option<String>,
    /// `info`, `warning` or `critical`.
    pub severity: String,
    pub message: String,
    pub created_at: String,
    pub resolved_at: Option<String>,
    pub product: Option<ProductSubject>,
    pub delivery: Option<DeliverySubject>,
}

/// Current state of the product of a stock alert.
#[derive(Clone, Deserialize)]
pub struct ProductSubject {
    pub sku: String,
    pub stock_quantity: i32,
    pub supplier_lead_days: i16,
    /// Forecast demand per day, `None` without any forecast.
    pub mean_daily: Option<f64>,
    pub cover_days: Option<f64>,
    /// Units to order, `None` when the stock lasts the supplier delay.
    pub suggested_quantity: Option<i64>,
}

#[derive(Clone, Deserialize)]
pub struct DeliverySubject {
    pub governorate: Option<String>,
    pub carrier_name: Option<String>,
    /// `assigned`, `in_transit`, `delivered` or `failed`.
    pub status: String,
    pub promised_at: Option<String>,
    pub distance_km: Option<f64>,
}

#[derive(Clone, Deserialize)]
pub struct AlertPage {
    pub items: Vec<Alert>,
    /// Alerts matching the filters, all pages included.
    pub total: i64,
}
