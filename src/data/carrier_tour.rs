//! A delivery of the day of a carrier, as the tour lists it.

use serde::Deserialize;

use crate::{data::day::Day, format};

#[derive(Clone, Deserialize)]
pub struct Stop {
    pub id: i64,
    pub order_id: i64,
    /// `assigned`, `in_transit`, `delivered` or `failed`.
    pub status: String,
    pub promised_at: Option<String>,
    pub finished_at: Option<String>,
    pub distance_km: Option<String>,
    pub delivery_address: Option<String>,
    pub delivery_phone: Option<String>,
    pub client_name: String,
    pub governorate: String,
    pub amount_to_collect: String,
    pub payment_method: Option<String>,
}

/// Figures of the header: how far the day is, what is left to drive and to collect.
pub struct Totals {
    pub done: usize,
    pub all: usize,
    pub km: f64,
    pub to_collect: i64,
}

const WEEKDAYS: [&str; 7] = [
    "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
];

impl Stop {
    pub fn started(&self) -> bool {
        self.status == "in_transit"
    }

    pub fn delivered(&self) -> bool {
        self.status == "delivered"
    }

    pub fn ended(&self) -> bool {
        self.delivered() || self.status == "failed"
    }

    /// Past the promised time and still on the road; ISO dates in UTC compare as text.
    pub fn late(&self, now: &str) -> bool {
        !self.ended()
            && self
                .promised_at
                .as_deref()
                .is_some_and(|promised| promised < now)
    }

    /// `"En retard"`, `"En route"`, `"Assignée"`, `"Livrée"` or `"Échec"`.
    pub fn badge(&self, now: &str) -> &'static str {
        match self.status.as_str() {
            "delivered" => "Livrée",
            "failed" => "Échec",
            _ if self.late(now) => "En retard",
            "in_transit" => "En route",
            _ => "Assignée",
        }
    }

    /// `"avant 18:00"`, or `"livrée à 10:42"` once it is over.
    pub fn time_text(&self) -> Option<String> {
        if self.ended() {
            let at = format::time(self.finished_at.as_deref()?)?;
            let verb = if self.delivered() {
                "livrée"
            } else {
                "échec"
            };
            return Some(format!("{verb} à {at}"));
        }
        Some(format!(
            "avant {}",
            format::time(self.promised_at.as_deref()?)?
        ))
    }

    pub fn km(&self) -> Option<f64> {
        self.distance_km.as_deref()?.parse().ok()
    }

    /// `"14,2 km"`.
    pub fn km_text(&self) -> Option<String> {
        Some(format!("{} km", self.km()?).replace('.', ","))
    }

    /// What the carrier collects, `None` when the order is already paid.
    pub fn collect(&self) -> Option<String> {
        format::thousandths(&self.amount_to_collect).filter(|due| *due > 0)?;
        Some(format!(
            "{} TND",
            format::grouped_amount(&self.amount_to_collect)
        ))
    }

    /// `"Payée par carte"` for an order that is paid.
    pub fn paid_text(&self) -> &'static str {
        match self.payment_method.as_deref() {
            Some("card") => "Payée par carte",
            Some("e_dinar") => "Payée par e-Dinar",
            Some("bank_transfer") => "Payée par virement",
            _ => "Payée",
        }
    }

    /// How long past the promised time it is, `"1 h 20"`; `None` when not late.
    pub fn late_by(&self, now: &str) -> Option<String> {
        if !self.late(now) {
            return None;
        }
        format::late_by(self.promised_at.as_deref()?, now)
    }

    /// `"Aujourd'hui avant 12:00"`.
    pub fn deadline_text(&self, now: &str) -> Option<String> {
        let mut text = format::deadline(self.promised_at.as_deref()?, now)?;
        text[..1].make_ascii_uppercase();
        Some(text)
    }

    /// How the order is paid, in the words of the detail.
    pub fn payment_text(&self) -> &'static str {
        match self.payment_method.as_deref() {
            Some("cash_on_delivery") => "À la livraison, en espèces",
            _ => self.paid_text(),
        }
    }

    /// `"Commande n° 88 412"`.
    pub fn order_text(&self) -> String {
        format!("Commande n° {}", format::order_number(self.order_id))
    }

    /// Whether it ended on `today`.
    pub fn ended_on(&self, today: &str) -> bool {
        self.ended()
            && self
                .finished_at
                .as_deref()
                .and_then(format::tunisian_iso_day)
                .as_deref()
                == Some(today)
    }
}

pub fn totals(todo: &[Stop], done: &[Stop]) -> Totals {
    Totals {
        done: done.len(),
        all: done.len() + todo.len(),
        km: todo.iter().filter_map(Stop::km).sum(),
        to_collect: todo
            .iter()
            .filter_map(|stop| format::thousandths(&stop.amount_to_collect))
            .sum(),
    }
}

/// `"Dimanche 29 novembre"` for the day it is.
pub fn today_title(today: Day) -> String {
    let (_, month, number) = today.parts();
    let name = WEEKDAYS[today.weekday()];
    let mut text = format!("{name} {number} {}", format::month_name(month));
    text[..1].make_ascii_uppercase();
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stop(status: &str, promised: &str, due: &str) -> Stop {
        Stop {
            id: 1,
            order_id: 88412,
            status: status.to_owned(),
            promised_at: Some(promised.to_owned()),
            finished_at: None,
            distance_km: Some("14.2".to_owned()),
            delivery_address: None,
            delivery_phone: None,
            client_name: "Amira Mansouri".to_owned(),
            governorate: "Sfax".to_owned(),
            amount_to_collect: due.to_owned(),
            payment_method: None,
        }
    }

    #[test]
    fn tells_the_state_of_a_stop() {
        let now = "2026-11-29T12:00:00Z";
        assert_eq!(
            stop("in_transit", "2026-11-29T17:00:00Z", "45").badge(now),
            "En route"
        );
        assert_eq!(
            stop("assigned", "2026-11-29T11:00:00Z", "45").badge(now),
            "En retard"
        );
        assert_eq!(
            stop("assigned", "2026-11-29T17:00:00Z", "45").badge(now),
            "Assignée"
        );
        assert_eq!(
            stop("assigned", "2026-11-29T17:00:00Z", "0").collect(),
            None
        );
        assert_eq!(
            stop("assigned", "2026-11-29T17:00:00Z", "45")
                .km_text()
                .as_deref(),
            Some("14,2 km")
        );
    }

    #[test]
    fn adds_up_what_is_left() {
        let todo = [
            stop("assigned", "2026-11-29T17:00:00Z", "45"),
            stop("assigned", "2026-11-29T17:00:00Z", "0"),
        ];
        let sums = totals(&todo, &[]);
        assert_eq!(sums.all, 2);
        assert_eq!(sums.to_collect, 45_000);
        assert!((sums.km - 28.4).abs() < 1e-9);
    }
}
