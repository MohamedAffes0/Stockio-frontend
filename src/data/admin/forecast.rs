//! Demand forecast by the ML service, and what the list of it shows.

use serde::Deserialize;

use crate::data::day::Day;

pub const PAGE_SIZE: i64 = 20;

/// Values of `sort` in the API and their name.
pub const SORTS: [(&str, &str); 3] = [
    ("cover_asc", "Couverture croissante"),
    ("cover_desc", "Couverture décroissante"),
    ("demand_desc", "Demande décroissante"),
];

/// Expected demand of one product, compared with its stock.
#[derive(Clone, Deserialize)]
pub struct ProductDemand {
    pub product_id: i64,
    pub sku: String,
    pub name: String,
    pub stock_quantity: i32,
    pub supplier_lead_days: i16,
    pub predicted_total: f64,
    pub mean_daily: f64,
    /// `None` without any demand.
    pub cover_days: Option<f64>,
}

#[derive(Clone, Deserialize)]
pub struct ForecastList {
    /// `YYYY-MM-DD`, first day of the window.
    pub from: String,
    pub days: i64,
    pub last_forecast_date: Option<String>,
    pub model_version: Option<String>,
    pub items: Vec<ProductDemand>,
    pub total: i64,
}

impl ForecastList {
    /// Days of the window that are forecast: fewer than asked once the last
    /// computation gets old.
    pub fn forecast_days(&self) -> i64 {
        let last = self.last_forecast_date.as_deref().and_then(Day::parse);
        Day::parse(&self.from)
            .zip(last)
            .map_or(0, |(from, last)| (last.since(from) + 1).clamp(0, self.days))
    }
}

/// The product of the curve, with its current stock.
#[derive(Clone, Deserialize)]
pub struct Stocked {
    pub name: String,
    pub stock_quantity: i32,
}

#[derive(Clone, Deserialize)]
pub struct DailyForecast {
    /// `YYYY-MM-DD`.
    pub target_date: String,
    pub predicted_qty: f64,
}

/// Index of the day whose demand empties the stock, `None` if it lasts longer.
pub fn runout(stock: i32, daily: &[f64]) -> Option<usize> {
    if stock <= 0 {
        return (!daily.is_empty()).then_some(0);
    }
    let mut demand = 0.0;
    daily.iter().position(|quantity| {
        demand += quantity;
        demand >= f64::from(stock)
    })
}

#[derive(Clone, Copy, PartialEq)]
pub struct Filter {
    pub category: Option<i32>,
    pub sort: &'static str,
    /// From 0.
    pub page: i64,
}

impl Default for Filter {
    fn default() -> Self {
        Self {
            category: None,
            sort: SORTS[0].0,
            page: 0,
        }
    }
}

impl Filter {
    /// Query string of `GET /forecasts`.
    pub fn query(&self) -> String {
        let mut query = format!(
            "sort={}&limit={PAGE_SIZE}&offset={}",
            self.sort,
            self.page * PAGE_SIZE
        );
        if let Some(category) = self.category {
            query.push_str(&format!("&category_id={category}"));
        }
        query
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_day_the_stock_runs_out() {
        let daily = [19.0, 19.5, 18.0, 16.0];
        assert_eq!(runout(60, &daily), Some(3));
        assert_eq!(runout(19, &daily), Some(0));
        assert_eq!(runout(0, &daily), Some(0));
        assert_eq!(runout(100, &daily), None);
        assert_eq!(runout(0, &[]), None);
    }

    #[test]
    fn writes_the_query_of_a_page() {
        assert_eq!(
            Filter::default().query(),
            "sort=cover_asc&limit=20&offset=0"
        );
        let filter = Filter {
            category: Some(3),
            sort: "demand_desc",
            page: 2,
        };
        assert_eq!(
            filter.query(),
            "sort=demand_desc&limit=20&offset=40&category_id=3"
        );
    }

    #[test]
    fn counts_the_forecast_days_left() {
        let list = |last: Option<&str>| ForecastList {
            from: "2026-12-01".to_owned(),
            days: 28,
            last_forecast_date: last.map(str::to_owned),
            model_version: None,
            items: Vec::new(),
            total: 0,
        };
        assert_eq!(list(Some("2026-12-27")).forecast_days(), 27);
        assert_eq!(list(Some("2027-01-20")).forecast_days(), 28);
        assert_eq!(list(Some("2026-11-20")).forecast_days(), 0);
        assert_eq!(list(None).forecast_days(), 0);
    }
}
