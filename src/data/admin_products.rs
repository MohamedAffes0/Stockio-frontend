//! The catalogue as an admin sees it, and the filters of the list.

use leptos_router::location::Url;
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

/// Number of products in each state.
#[derive(Clone, Deserialize)]
pub struct Counts {
    pub all: i64,
    pub out_of_stock: i64,
    pub low_stock: i64,
    pub on_promotion: i64,
    pub inactive: i64,
}

#[derive(Clone, Copy, PartialEq)]
pub enum State {
    OutOfStock,
    LowStock,
    OnPromotion,
    Inactive,
}

impl State {
    pub const ALL: [Self; 4] = [
        Self::OutOfStock,
        Self::LowStock,
        Self::OnPromotion,
        Self::Inactive,
    ];

    /// Value of `?filtre=` in the address of the page.
    pub fn slug(self) -> &'static str {
        match self {
            Self::OutOfStock => "rupture",
            Self::LowStock => "stock-bas",
            Self::OnPromotion => "promotion",
            Self::Inactive => "inactifs",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.slug() == slug)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::OutOfStock => "En rupture",
            Self::LowStock => "Stock bas",
            Self::OnPromotion => "En promotion",
            Self::Inactive => "Inactifs",
        }
    }

    pub fn count(self, counts: &Counts) -> i64 {
        match self {
            Self::OutOfStock => counts.out_of_stock,
            Self::LowStock => counts.low_stock,
            Self::OnPromotion => counts.on_promotion,
            Self::Inactive => counts.inactive,
        }
    }

    fn api(self) -> &'static str {
        match self {
            Self::OutOfStock => "out_of_stock",
            Self::LowStock => "low_stock",
            Self::OnPromotion => "on_promotion",
            Self::Inactive => "inactive",
        }
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct Filter {
    pub state: Option<State>,
    pub category: Option<i32>,
    pub search: String,
    /// From 0.
    pub page: i64,
}

impl Filter {
    /// Query string of `GET /products`.
    pub fn query(&self) -> String {
        let mut query = format!("limit={PAGE_SIZE}&offset={}", self.page * PAGE_SIZE);
        if let Some(state) = self.state {
            query.push_str(&format!("&state={}", state.api()));
        }
        if let Some(category) = self.category {
            query.push_str(&format!("&category_id={category}"));
        }
        let search = self.search.trim();
        if !search.is_empty() {
            query.push_str(&format!("&q={}", Url::escape(search)));
        }
        query
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_query_of_a_page() {
        assert_eq!(Filter::default().query(), "limit=9&offset=0");
        let filter = Filter {
            state: Some(State::LowStock),
            category: Some(3),
            search: "  ".to_owned(),
            page: 2,
        };
        assert_eq!(
            filter.query(),
            "limit=9&offset=18&state=low_stock&category_id=3"
        );
    }

    #[test]
    fn reads_the_filter_of_the_address() {
        for state in State::ALL {
            assert!(State::from_slug(state.slug()) == Some(state));
        }
        assert!(State::from_slug("autre").is_none());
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
