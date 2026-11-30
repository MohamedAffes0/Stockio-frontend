//! The orders as an admin lists them, and the statuses that filter them.

use serde::Deserialize;

use crate::format::{self, order_number};

pub const PAGE_SIZE: i64 = 9;

#[derive(Clone, Deserialize)]
pub struct AdminOrder {
    pub id: i64,
    pub client_name: String,
    /// Units ordered, all lines together.
    pub item_count: i64,
    pub status: String,
    pub ordered_at: String,
    pub governorate: String,
    pub total: String,
    pub payment_method: Option<String>,
    pub payment_status: Option<String>,
}

#[derive(Clone, Deserialize)]
pub struct OrderPage {
    pub items: Vec<AdminOrder>,
    pub total: i64,
}

/// Number of orders in each status.
#[derive(Clone, Deserialize)]
pub struct Counts {
    pub all: i64,
    pub pending: i64,
    pub confirmed: i64,
    pub shipped: i64,
    pub delivered: i64,
    pub cancelled: i64,
    pub returned: i64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Pending,
    Confirmed,
    Shipped,
    Delivered,
    Returned,
    Cancelled,
}

impl Status {
    /// In the order of the filters.
    pub const ALL: [Self; 6] = [
        Self::Pending,
        Self::Confirmed,
        Self::Shipped,
        Self::Delivered,
        Self::Returned,
        Self::Cancelled,
    ];

    /// Value of `orders.status`.
    pub fn value(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Confirmed => "confirmed",
            Self::Shipped => "shipped",
            Self::Delivered => "delivered",
            Self::Returned => "returned",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_value(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.value() == value)
    }

    /// Value of `?filtre=` in the address of the page.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Pending => "en-attente",
            Self::Confirmed => "confirmees",
            Self::Shipped => "expediees",
            Self::Delivered => "livrees",
            Self::Returned => "retournees",
            Self::Cancelled => "annulees",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.slug() == slug)
    }

    /// Name of the filter.
    pub fn filter_name(self) -> &'static str {
        match self {
            Self::Pending => "En attente",
            Self::Confirmed => "Confirmées",
            Self::Shipped => "Expédiées",
            Self::Delivered => "Livrées",
            Self::Returned => "Retournées",
            Self::Cancelled => "Annulées",
        }
    }

    /// State of one order.
    pub fn name(self) -> &'static str {
        match self {
            Self::Pending => "En attente",
            Self::Confirmed => "Confirmée",
            Self::Shipped => "Expédiée",
            Self::Delivered => "Livrée",
            Self::Returned => "Retournée",
            Self::Cancelled => "Annulée",
        }
    }

    pub fn count(self, counts: &Counts) -> i64 {
        match self {
            Self::Pending => counts.pending,
            Self::Confirmed => counts.confirmed,
            Self::Shipped => counts.shipped,
            Self::Delivered => counts.delivered,
            Self::Returned => counts.returned,
            Self::Cancelled => counts.cancelled,
        }
    }
}

/// How an order is paid; a method not known yet is shown as sent.
pub fn payment_method(value: &str) -> &str {
    match value {
        "cash_on_delivery" => "À la livraison",
        "card" => "Carte",
        "e_dinar" => "e-Dinar",
        "bank_transfer" => "Virement",
        other => other,
    }
}

/// Where the payment stands, with the class that colors it.
pub fn payment_status(value: &str) -> (&str, &'static str) {
    match value {
        "pending" => ("En attente", "waiting"),
        "paid" => ("Payée", "paid"),
        "failed" => ("Échouée", "failed"),
        "refunded" => ("Remboursée", "refunded"),
        other => (other, "refunded"),
    }
}

/// `3 214 commandes en novembre · 23 en attente de confirmation`, without the
/// parts not loaded yet.
pub fn summary(of_month: Option<i64>, month: &str, pending: Option<i64>) -> String {
    let placed = of_month.map(|count| match count {
        0 => format!("Aucune commande en {month}"),
        1 => format!("1 commande en {month}"),
        _ => format!("{} commandes en {month}", order_number(count)),
    });
    let waiting = pending.map(|count| match count {
        0 => "aucune en attente de confirmation".to_owned(),
        _ => format!("{} en attente de confirmation", order_number(count)),
    });
    [placed, waiting]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

/// `29 nov., 14:32`, in Tunisian time.
pub fn moment(date: &str) -> String {
    match (format::short_day(date), format::time(date)) {
        (Some(day), Some(time)) => format!("{day}, {time}"),
        _ => date.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_status_of_an_address_and_of_an_order() {
        for status in Status::ALL {
            assert_eq!(Status::from_slug(status.slug()), Some(status));
            assert_eq!(Status::from_value(status.value()), Some(status));
        }
        assert_eq!(Status::from_slug("autre"), None);
    }

    #[test]
    fn sums_up_the_month() {
        assert_eq!(
            summary(Some(3214), "novembre", Some(23)),
            "3 214 commandes en novembre · 23 en attente de confirmation"
        );
        assert_eq!(
            summary(Some(0), "décembre", Some(0)),
            "Aucune commande en décembre · aucune en attente de confirmation"
        );
        assert_eq!(summary(Some(1), "mai", None), "1 commande en mai");
        assert_eq!(summary(None, "mai", None), "");
    }

    #[test]
    fn writes_when_an_order_was_placed() {
        assert_eq!(moment("2026-11-29T13:32:00Z"), "29 nov., 14:32");
        assert_eq!(moment("bientôt"), "bientôt");
    }
}
