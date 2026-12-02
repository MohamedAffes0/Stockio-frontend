//! A delivery a carrier has finished, as the history lists it.

use serde::Deserialize;

use crate::{data::day::Day, format};

#[derive(Clone, Deserialize)]
pub struct Finished {
    pub id: i64,
    pub order_id: i64,
    /// `delivered` or `failed`.
    pub status: String,
    pub promised_at: Option<String>,
    pub shipped_at: Option<String>,
    pub finished_at: Option<String>,
    pub distance_km: Option<String>,
    pub delivery_address: Option<String>,
    pub delivery_phone: Option<String>,
    pub delay_reason: Option<String>,
    pub client_rating: Option<u8>,
    pub client_name: String,
    pub governorate: String,
    pub order_total: String,
    pub payment_method: Option<String>,
}

const WEEKDAYS: [&str; 7] = [
    "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
];

/// What the carrier wrote when it failed or came late.
fn reason(code: &str) -> &'static str {
    match code {
        "trafic" => "trafic",
        "meteo" => "météo",
        "client_absent" => "client absent",
        "adresse_incorrecte" => "adresse incorrecte",
        "panne" => "panne",
        _ => "autre raison",
    }
}

impl Finished {
    pub fn delivered(&self) -> bool {
        self.status == "delivered"
    }

    /// `"Livraison n° 7 · Commande n° 88 412"`.
    pub fn numbers(&self) -> String {
        let (delivery, order) = (self.id, format::order_number(self.order_id));
        format!("Livraison n° {delivery} · Commande n° {order}")
    }

    /// Whether a search matches the client's name, or the start of the number
    /// of the delivery or of the order (`#`, spaces and `n°` are ignored).
    pub fn matches(&self, search: &str) -> bool {
        let search = search.trim().to_lowercase();
        if search.is_empty() {
            return true;
        }
        if self.client_name.to_lowercase().contains(&search) {
            return true;
        }
        let digits: String = search.chars().filter(char::is_ascii_digit).collect();
        let only_numbers = search
            .chars()
            .all(|c| c.is_ascii_digit() || c.is_whitespace() || c == '#' || c == 'n' || c == '°');
        only_numbers
            && !digits.is_empty()
            && (self.id.to_string().starts_with(&digits)
                || self.order_id.to_string().starts_with(&digits))
    }

    /// Tunisian day it ended, `"2026-11-28"`.
    pub fn day(&self) -> Option<String> {
        format::tunisian_iso_day(self.finished_at.as_deref()?)
    }

    /// Later than promised; ISO dates in UTC compare as text.
    pub fn late(&self) -> bool {
        match (&self.finished_at, &self.promised_at) {
            (Some(done), Some(promised)) => self.delivered() && done > promised,
            _ => false,
        }
    }

    /// The reason of a failure or a delay, in words.
    pub fn reason(&self) -> Option<&'static str> {
        self.delay_reason.as_deref().map(reason)
    }

    /// `"Livrée à 10:42 · à l'heure"`, `"Client absent"`.
    pub fn summary(&self) -> String {
        let why = self.delay_reason.as_deref().map(reason);
        if !self.delivered() {
            let why = why.unwrap_or("non livrée");
            let mut text = why.to_owned();
            text[..1].make_ascii_uppercase();
            return text;
        }
        let at = self.finished_at.as_deref().and_then(format::time);
        let at = at.map_or_else(|| "Livrée".to_owned(), |at| format!("Livrée à {at}"));
        match (self.late(), why) {
            (true, Some(why)) => format!("{at} · retard : {why}"),
            (true, None) => format!("{at} · en retard"),
            (false, _) => format!("{at} · à l'heure"),
        }
    }

    /// Right-hand text: what the carrier collected, or how it was paid.
    pub fn payment(&self) -> String {
        if !self.delivered() {
            return format::price("0");
        }
        match self.payment_method.as_deref() {
            Some("cash_on_delivery") => format!("{} encaissés", format::price(&self.order_total)),
            Some("card") => "Payée par carte".to_owned(),
            Some("e_dinar") => "Payée par e-Dinar".to_owned(),
            Some("bank_transfer") => "Payée par virement".to_owned(),
            _ => "Payée".to_owned(),
        }
    }
}

/// `"AUJOURD'HUI"` style title of a day, written `"Samedi 28 novembre"`.
pub fn day_title(iso_day: &str, today: Day) -> String {
    let Some(day) = Day::parse(iso_day) else {
        return "Date inconnue".to_owned();
    };
    if day == today {
        return "Aujourd'hui".to_owned();
    }
    let (_, month, number) = day.parts();
    let name = WEEKDAYS[day.weekday()];
    format!("{name} {number} {}", format::month_name(month))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn delivery(status: &str, done: &str, promised: &str, why: Option<&str>) -> Finished {
        Finished {
            id: 7,
            order_id: 88412,
            status: status.to_owned(),
            promised_at: Some(promised.to_owned()),
            shipped_at: None,
            finished_at: Some(done.to_owned()),
            distance_km: None,
            delivery_address: None,
            delivery_phone: None,
            delay_reason: why.map(str::to_owned),
            client_rating: None,
            client_name: "Nour Ayadi".to_owned(),
            governorate: "Sfax".to_owned(),
            order_total: "36.9".to_owned(),
            payment_method: Some("cash_on_delivery".to_owned()),
        }
    }

    #[test]
    fn tells_on_time_and_late_deliveries() {
        let early = delivery(
            "delivered",
            "2026-11-28T09:42:00Z",
            "2026-11-28T15:00:00Z",
            None,
        );
        assert_eq!(early.summary(), "Livrée à 10:42 · à l'heure");
        let late = delivery(
            "delivered",
            "2026-11-28T10:58:00Z",
            "2026-11-28T10:00:00Z",
            Some("trafic"),
        );
        assert_eq!(late.summary(), "Livrée à 11:58 · retard : trafic");
        assert_eq!(late.day().as_deref(), Some("2026-11-28"));
    }

    #[test]
    fn writes_failures_and_payments() {
        let failed = delivery(
            "failed",
            "2026-11-28T09:00:00Z",
            "2026-11-28T15:00:00Z",
            Some("client_absent"),
        );
        assert_eq!(failed.summary(), "Client absent");
        assert_eq!(failed.payment(), "0,000 TND");
        let cash = delivery(
            "delivered",
            "2026-11-28T09:00:00Z",
            "2026-11-28T15:00:00Z",
            None,
        );
        assert_eq!(cash.payment(), "36,900 TND encaissés");
    }

    #[test]
    fn numbers_the_delivery_and_its_order() {
        let done = delivery(
            "delivered",
            "2026-11-28T09:00:00Z",
            "2026-11-28T15:00:00Z",
            None,
        );
        assert_eq!(done.numbers(), "Livraison n° 7 · Commande n° 88 412");
    }

    #[test]
    fn searches_by_name_and_numbers() {
        let done = delivery(
            "delivered",
            "2026-11-28T09:00:00Z",
            "2026-11-28T15:00:00Z",
            None,
        );
        assert!(done.matches(""));
        assert!(done.matches("  nour"));
        assert!(done.matches("AYADI"));
        assert!(done.matches("7"));
        assert!(done.matches("#88 41"));
        assert!(!done.matches("9"));
        assert!(!done.matches("karim"));
    }

    #[test]
    fn titles_the_days() {
        let today = Day::new(2026, 12, 2);
        assert_eq!(day_title("2026-12-02", today), "Aujourd'hui");
        assert_eq!(day_title("2026-11-28", today), "samedi 28 novembre");
    }
}
