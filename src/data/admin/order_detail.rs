//! One order as `/orders/{id}` returns it to an admin.

use serde::Deserialize;

use crate::{data::models::Delivery, format};

#[derive(Clone, Deserialize)]
pub struct OrderSheet {
    pub id: i64,
    pub client_id: i64,
    pub client_name: String,
    pub client_email: String,
    /// Units ordered, all lines together.
    pub item_count: i64,
    pub status: String,
    pub ordered_at: String,
    pub governorate: String,
    /// Empty for the orders of the sample data, as the phone.
    pub delivery_address: Option<String>,
    pub delivery_phone: Option<String>,
    pub subtotal: String,
    pub promo_discount: String,
    pub coupon_discount: String,
    pub shipping_fee: String,
    pub total: String,
    pub coupon_code: Option<String>,
    pub payment_method: Option<String>,
    pub payment_status: Option<String>,
    pub paid_at: Option<String>,
    pub items: Vec<SheetLine>,
    /// `None` before a carrier is assigned.
    pub delivery: Option<Delivery>,
}

#[derive(Clone, Deserialize)]
pub struct SheetLine {
    pub name: String,
    pub sku: String,
    pub image: Option<String>,
    pub quantity: i32,
    /// Price when the order was placed, before the promotion.
    pub unit_price: String,
    pub line_total: String,
    pub promo_percent: Option<String>,
}

impl SheetLine {
    /// Price of the line before its promotion, if it had one.
    pub fn before_promotion(&self) -> Option<String> {
        self.promo_percent.as_ref()?;
        let gross = format::thousandths(&self.unit_price)? * i64::from(self.quantity);
        Some(format::price(&format::amount(gross)))
    }
}

/// `None` for a discount of zero.
pub fn discount(amount: &str) -> Option<String> {
    let millimes = format::thousandths(amount)?;
    (millimes > 0).then(|| format!("−{}", format::price(amount)))
}

impl OrderSheet {
    /// The next step an admin takes here; the others come from the delivery.
    pub fn can_confirm(&self) -> bool {
        self.status == "pending"
    }

    /// A confirmed order waits for its carrier.
    pub fn can_assign(&self) -> bool {
        self.status == "confirmed" && self.delivery.is_none()
    }

    /// Possible until the order is shipped.
    pub fn can_cancel(&self) -> bool {
        matches!(self.status.as_str(), "pending" | "confirmed")
    }

    fn cash(&self) -> bool {
        self.payment_method.as_deref() == Some("cash_on_delivery")
    }

    /// Money the carrier still has to receive.
    pub fn to_collect(&self) -> bool {
        self.cash()
            && self.payment_status.as_deref() == Some("pending")
            && !matches!(self.status.as_str(), "cancelled" | "returned")
    }

    pub fn total_label(&self) -> &'static str {
        match self.payment_status.as_deref() {
            Some("paid") => "Total payé",
            _ if self.to_collect() => "Total à encaisser",
            _ => "Total",
        }
    }

    /// `"En attente · 59,100 TND à encaisser"`.
    pub fn payment_line(&self, now: &str) -> String {
        let total = format::price(&self.total);
        match self.payment_status.as_deref() {
            Some("pending") if self.to_collect() => format!("En attente · {total} à encaisser"),
            Some("pending") => format!("En attente · {total}"),
            Some("paid") => match self
                .paid_at
                .as_deref()
                .and_then(|at| format::day_from(at, now))
            {
                Some(day) => format!("Payée {day} · {total}"),
                None => format!("Payée · {total}"),
            },
            Some("failed") => "Échouée · rien à encaisser".to_owned(),
            Some("refunded") => format!("Remboursée · {total}"),
            _ => total,
        }
    }
}

/// `"Gouvernorat de Sfax"`, with the elisions French asks for.
pub fn governorate_of(name: &str) -> String {
    match name.strip_prefix("Le ") {
        Some(rest) => format!("Gouvernorat du {rest}"),
        None if name.starts_with(['A', 'E', 'I', 'O', 'U']) => format!("Gouvernorat d'{name}"),
        None => format!("Gouvernorat de {name}"),
    }
}

#[cfg(test)]
pub(super) fn sample(status: &str) -> OrderSheet {
    OrderSheet {
        id: 90698,
        client_id: 783,
        client_name: "Amira Mansouri".to_owned(),
        client_email: "amira@exemple.tn".to_owned(),
        item_count: 1,
        status: status.to_owned(),
        ordered_at: "2026-12-01T13:32:00Z".to_owned(),
        governorate: "Sfax".to_owned(),
        delivery_address: Some("Route de Teniour".to_owned()),
        delivery_phone: Some("98123456".to_owned()),
        subtotal: "52.900".to_owned(),
        promo_discount: "0.800".to_owned(),
        coupon_discount: "0".to_owned(),
        shipping_fee: "7.000".to_owned(),
        total: "59.100".to_owned(),
        coupon_code: None,
        payment_method: Some("cash_on_delivery".to_owned()),
        payment_status: Some("pending".to_owned()),
        paid_at: None,
        items: Vec::new(),
        delivery: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_the_actions_of_each_status() {
        let actions = |status| {
            let order = sample(status);
            (order.can_confirm(), order.can_cancel())
        };
        assert_eq!(actions("pending"), (true, true));
        assert_eq!(actions("confirmed"), (false, true));
        assert_eq!(actions("shipped"), (false, false));
        assert_eq!(actions("cancelled"), (false, false));
        assert!(sample("confirmed").can_assign() && !sample("pending").can_assign());
    }

    #[test]
    fn words_the_payment() {
        let now = "2026-12-01T15:00:00Z";
        let mut order = sample("pending");
        assert_eq!(order.total_label(), "Total à encaisser");
        assert_eq!(
            order.payment_line(now),
            "En attente · 59,100 TND à encaisser"
        );
        order.payment_status = Some("paid".to_owned());
        order.paid_at = Some("2026-12-01T14:00:00Z".to_owned());
        assert_eq!(order.total_label(), "Total payé");
        assert_eq!(order.payment_line(now), "Payée aujourd'hui · 59,100 TND");
    }

    #[test]
    fn shows_only_real_discounts() {
        assert_eq!(discount("0.800").as_deref(), Some("−0,800 TND"));
        assert_eq!(discount("0"), None);
    }

    #[test]
    fn names_the_governorate() {
        assert_eq!(governorate_of("Sfax"), "Gouvernorat de Sfax");
        assert_eq!(governorate_of("Ariana"), "Gouvernorat d'Ariana");
        assert_eq!(governorate_of("Le Kef"), "Gouvernorat du Kef");
    }
}
