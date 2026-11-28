//! Shapes of the backend responses, limited to the displayed fields.
//! Amounts and dates are text, as in JSON.

use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Category {
    pub name: String,
    /// URL of the SVG file uploaded by an admin.
    pub icon: Option<String>,
}

#[derive(Clone, Deserialize)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub brand: Option<String>,
    /// Image URLs, main one first.
    pub images: Vec<String>,
    pub unit_price: String,
    pub promo_percent: Option<String>,
    pub promo_price: Option<String>,
    pub promo_ends_at: Option<String>,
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
}

#[derive(Clone, Deserialize)]
pub struct User {
    pub full_name: String,
}
