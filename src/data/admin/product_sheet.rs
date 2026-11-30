//! Everything the backend tells an admin about one product.

use serde::Deserialize;

use crate::data::admin::product_form::{Draft, typed_price};

#[derive(Clone, Deserialize)]
pub struct ProductSheet {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub category_id: i32,
    pub brand: Option<String>,
    pub description: Option<String>,
    /// Image URLs, main one first.
    pub images: Vec<String>,
    pub unit_price: String,
    pub cost_price: String,
    pub promo_percent: Option<String>,
    pub promo_price: Option<String>,
    pub promo_ends_at: Option<String>,
    pub is_perishable: bool,
    pub is_active: bool,
    pub stock_quantity: i32,
    pub reorder_point: i32,
    pub supplier_lead_days: i16,
    pub created_at: String,
}

impl ProductSheet {
    /// The fields of the form showing this product.
    pub fn draft(&self) -> Draft {
        Draft {
            name: self.name.clone(),
            brand: self.brand.clone().unwrap_or_default(),
            category: self.category_id.to_string(),
            sku: self.sku.clone(),
            description: self.description.clone().unwrap_or_default(),
            price: typed_price(&self.unit_price),
            cost: typed_price(&self.cost_price),
            reorder_point: self.reorder_point.to_string(),
            lead_days: self.supplier_lead_days.to_string(),
            stock: String::new(),
            active: self.is_active,
            perishable: self.is_perishable,
        }
    }
}
