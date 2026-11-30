//! What an admin types about a product, checked before it is sent.

use serde::Serialize;

use crate::format::{amount, price, thousandths};

/// Largest amount the backend stores, in millimes.
const MAX_PRICE: i64 = 9_999_999_999;

/// The fields as typed.
#[derive(Clone, Default)]
pub struct Draft {
    pub name: String,
    pub brand: String,
    /// Id of the category, empty before the choice.
    pub category: String,
    pub sku: String,
    pub description: String,
    pub price: String,
    pub cost: String,
    pub reorder_point: String,
    pub lead_days: String,
    /// Initial stock, at creation only.
    pub stock: String,
    pub active: bool,
    pub perishable: bool,
}

/// Body of `POST /products` and `PUT /products/{id}`.
#[derive(Debug, Serialize)]
pub struct ProductInput {
    pub sku: String,
    pub name: String,
    pub category_id: i32,
    pub brand: Option<String>,
    pub description: Option<String>,
    pub unit_price: String,
    pub cost_price: String,
    pub is_perishable: bool,
    pub reorder_point: i32,
    pub supplier_lead_days: i16,
    pub is_active: bool,
    /// Refused by `PUT`, hence absent from it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_quantity: Option<i32>,
}

/// Millimes of a typed price: `"37,8"` or `"37.800 TND"`. `None` unless it is a
/// positive amount with three decimals at most.
pub fn millimes(text: &str) -> Option<i64> {
    let text = text.trim().trim_end_matches("TND").trim().replace(',', ".");
    let (units, decimals) = text.split_once('.').unwrap_or((&text, ""));
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let valid = !units.is_empty() && digits(units) && digits(decimals) && decimals.len() <= 3;
    valid
        .then(|| thousandths(&text))
        .flatten()
        .filter(|value| *value <= MAX_PRICE)
}

/// `"37,800"`, as the field shows a price of the backend.
pub fn typed_price(value: &str) -> String {
    price(value).replace(" TND", "")
}

/// `Marge : 11,340 TND · 30 %`, the share being that of the selling price.
/// `None` until both prices can be read.
pub fn margin(price_text: &str, cost_text: &str) -> Option<String> {
    let (sale, cost) = (millimes(price_text)?, millimes(cost_text)?);
    let margin = sale - cost;
    let sign = if margin < 0 { "−" } else { "" };
    let money = price(&amount(margin.abs()));
    if sale == 0 {
        return Some(format!("Marge : {sign}{money}"));
    }
    // Rounded to the percent.
    let share = (margin.abs() * 100 + sale / 2) / sale;
    Some(format!("Marge : {sign}{money} · {sign}{share} %"))
}

fn required(text: &str, missing: &'static str) -> Result<String, &'static str> {
    Some(text.trim())
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .ok_or(missing)
}

fn optional(text: &str) -> Option<String> {
    required(text, "").ok()
}

fn count<T: std::str::FromStr + PartialOrd + Default>(
    text: &str,
    wrong: &'static str,
) -> Result<T, &'static str> {
    text.trim()
        .parse()
        .ok()
        .filter(|value| *value >= T::default())
        .ok_or(wrong)
}

impl Draft {
    /// A new product: active, with the default delay of the database.
    pub fn new() -> Self {
        Self {
            reorder_point: "0".to_owned(),
            lead_days: "7".to_owned(),
            stock: "0".to_owned(),
            active: true,
            ..Self::default()
        }
    }

    /// What to send, or what to correct. `creating` sends the initial stock.
    pub fn input(&self, creating: bool) -> Result<ProductInput, &'static str> {
        let money = |text: &str, wrong| millimes(text).map(amount).ok_or(wrong);
        Ok(ProductInput {
            name: required(&self.name, "Donnez un nom au produit.")?,
            category_id: self
                .category
                .parse()
                .map_err(|_| "Choisissez une catégorie.")?,
            sku: required(&self.sku, "Donnez une référence au produit.")?,
            brand: optional(&self.brand),
            description: optional(&self.description),
            unit_price: money(
                &self.price,
                "Prix de vente invalide : un montant à 3 décimales au plus.",
            )?,
            cost_price: money(
                &self.cost,
                "Prix d'achat invalide : un montant à 3 décimales au plus.",
            )?,
            reorder_point: count(
                &self.reorder_point,
                "Le seuil de réapprovisionnement est un nombre entier, 0 ou plus.",
            )?,
            supplier_lead_days: count(
                &self.lead_days,
                "Le délai fournisseur est un nombre entier de jours, 0 ou plus.",
            )?,
            stock_quantity: creating
                .then(|| {
                    count(
                        &self.stock,
                        "Le stock initial est un nombre entier, 0 ou plus.",
                    )
                })
                .transpose()?,
            is_active: self.active,
            is_perishable: self.perishable,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_typed_prices() {
        assert_eq!(millimes("37,8"), Some(37_800));
        assert_eq!(millimes(" 37.800 TND "), Some(37_800));
        assert_eq!(millimes("150"), Some(150_000));
        for wrong in ["", "-1", "1,2345", "douze", "1.2.3", ",5", "10000000"] {
            assert_eq!(millimes(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn writes_the_margin() {
        let margin = |sale, cost| margin(sale, cost).unwrap();
        assert_eq!(margin("37,800", "26,460"), "Marge : 11,340 TND · 30 %");
        assert_eq!(margin("10", "12"), "Marge : −2,000 TND · −20 %");
        assert_eq!(margin("0", "0"), "Marge : 0,000 TND");
        assert_eq!(super::margin("", "1"), None);
    }

    #[test]
    fn checks_the_fields_before_sending_them() {
        let draft = Draft {
            name: " Huile ".to_owned(),
            category: "3".to_owned(),
            sku: "ALI-1".to_owned(),
            price: "37,8".to_owned(),
            cost: "20".to_owned(),
            stock: "5".to_owned(),
            ..Draft::new()
        };
        let input = draft.input(true).unwrap();
        assert_eq!(input.name, "Huile");
        assert_eq!(input.unit_price, "37.800");
        assert_eq!(input.stock_quantity, Some(5));
        assert_eq!(input.brand, None);
        assert_eq!(draft.input(false).unwrap().stock_quantity, None);

        let refused = |change: fn(&mut Draft)| {
            let mut wrong = draft.clone();
            change(&mut wrong);
            wrong.input(true).is_err()
        };
        assert!(refused(|draft| draft.category.clear()));
        assert!(refused(|draft| draft.name = "  ".to_owned()));
        assert!(refused(|draft| draft.lead_days = "-1".to_owned()));
        assert!(refused(|draft| draft.stock = "1,5".to_owned()));
    }
}
