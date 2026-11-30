//! The catalogue as an admin sees it.

use serde::Deserialize;

pub const PAGE_SIZE: i64 = 9;

/// A product with its stock, sent to admins only.
#[derive(Clone, Deserialize)]
pub struct StockedProduct {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub category_id: i32,
    pub brand: Option<String>,
    /// Image URLs, main one first.
    pub images: Vec<String>,
    pub unit_price: String,
    pub promo_price: Option<String>,
    pub stock_quantity: i32,
    pub reorder_point: i32,
    pub supplier_lead_days: i16,
    pub is_active: bool,
    /// Days the stock lasts, `None` without any expected demand.
    pub cover_days: Option<f64>,
}

#[derive(Debug, PartialEq)]
pub enum Stock {
    Out,
    Low,
    Fine,
}

impl StockedProduct {
    /// As the backend counts them: only active products are short of stock.
    pub fn stock(&self) -> Stock {
        match self.stock_quantity {
            _ if !self.is_active => Stock::Fine,
            0 => Stock::Out,
            units if units <= self.reorder_point => Stock::Low,
            _ => Stock::Fine,
        }
    }
}

#[derive(Clone, Deserialize)]
pub struct ProductPage {
    pub items: Vec<StockedProduct>,
    pub total: i64,
}

/// Query string of `GET /products` for a page, from 0.
pub fn query(page: i64) -> String {
    format!("limit={PAGE_SIZE}&offset={}", page * PAGE_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_query_of_a_page() {
        assert_eq!(query(0), "limit=9&offset=0");
        assert_eq!(query(2), "limit=9&offset=18");
    }

    #[test]
    fn tells_the_short_stocks_of_active_products() {
        let stock = |stock_quantity, is_active| {
            StockedProduct {
                id: 1,
                sku: String::new(),
                name: String::new(),
                category_id: 1,
                brand: None,
                images: Vec::new(),
                unit_price: String::new(),
                promo_price: None,
                stock_quantity,
                reorder_point: 25,
                supplier_lead_days: 7,
                is_active,
                cover_days: None,
            }
            .stock()
        };
        assert_eq!(stock(0, true), Stock::Out);
        assert_eq!(stock(25, true), Stock::Low);
        assert_eq!(stock(26, true), Stock::Fine);
        assert_eq!(stock(0, false), Stock::Fine);
    }
}
