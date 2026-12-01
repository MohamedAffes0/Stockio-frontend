//! Shapes of the backend responses, limited to the displayed fields.
//! Amounts and dates are text, as in JSON.

use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Category {
    pub id: i32,
    pub name: String,
    /// URL of the SVG file uploaded by an admin.
    pub icon: Option<String>,
    /// Only in the list an admin reads: inactive products are counted.
    #[serde(default)]
    pub product_count: Option<u64>,
}

#[derive(Clone, Deserialize)]
pub struct Product {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub category_id: i32,
    pub brand: Option<String>,
    pub description: Option<String>,
    /// Image URLs, main one first.
    pub images: Vec<String>,
    pub unit_price: String,
    pub promo_percent: Option<String>,
    pub promo_price: Option<String>,
    pub promo_ends_at: Option<String>,
    pub is_perishable: bool,
    pub in_stock: bool,
    /// Not sent by `GET /products`: filled from the reviews.
    #[serde(skip)]
    pub rating: Option<Rating>,
}

#[derive(Clone)]
pub struct Rating {
    pub average: f64,
    pub count: u32,
}

#[derive(Clone, Deserialize)]
pub struct Recommendation {
    pub product: Product,
    /// Always `false` for a visitor.
    pub already_bought: bool,
    /// Product of the cart this one is often bought with, for cart suggestions.
    pub related_to_product_id: Option<i64>,
}

#[derive(Clone, Deserialize)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub full_name: String,
    pub phone: Option<String>,
    /// `client`, `admin` or `carrier`.
    pub role: String,
}

#[derive(Clone, Deserialize)]
pub struct Coupon {
    pub code: String,
    pub discount_percent: String,
    pub min_order_amount: String,
    pub ends_at: String,
    /// `None` for a public coupon, the connected client for a personal one.
    pub client_id: Option<i64>,
}

#[derive(Clone, Deserialize)]
pub struct Delivery {
    pub id: i64,
    pub order_id: i64,
    /// `assigned`, `in_transit`, `delivered` or `failed`.
    pub status: String,
    pub promised_at: Option<String>,
    pub carrier_company: Option<String>,
    pub carrier_phone: Option<String>,
    pub shipped_at: Option<String>,
    pub delivered_at: Option<String>,
    pub distance_km: Option<String>,
    pub client_rating: Option<u8>,
}

#[derive(Clone, Deserialize)]
pub struct Order {
    pub id: i64,
    /// `pending`, `confirmed`, `shipped` or `delivered` while being delivered.
    pub status: String,
    pub total: String,
}

#[derive(Clone, Deserialize)]
pub struct Reviews {
    /// `None` without any rating.
    pub average: Option<f64>,
    pub total: u32,
    /// Number of ratings of 1, 2, 3, 4 and 5, in this order.
    pub distribution: [u32; 5],
    /// Rating given by the connected client, if any.
    pub own_rating: Option<u8>,
}

#[derive(Clone, Deserialize)]
pub struct Shipping {
    pub fee: String,
    /// Shipping is free from this amount.
    pub free_threshold: String,
}

#[derive(Clone, Deserialize)]
pub struct CurrentState {
    /// Orders waiting for their confirmation.
    pub pending_orders: i64,
    /// Deliveries assigned or in transit.
    pub deliveries_in_progress: i64,
    /// Active products without stock.
    pub out_of_stock: i64,
    /// Active products in stock, at or below their reorder point.
    pub low_stock: i64,
    /// Open stockout and overstock alerts.
    pub open_stock_alerts: i64,
    /// Open delivery delay alerts.
    pub open_delay_alerts: i64,
}
