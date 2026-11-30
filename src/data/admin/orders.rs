//! The orders as an admin lists them, and the statuses that filter them.

use serde::Deserialize;

use crate::format;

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
    fn writes_when_an_order_was_placed() {
        assert_eq!(moment("2026-11-29T13:32:00Z"), "29 nov., 14:32");
        assert_eq!(moment("bientôt"), "bientôt");
    }
}
