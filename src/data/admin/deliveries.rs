//! The deliveries as an admin follows them, and the tabs that sort them.

use serde::Deserialize;

use crate::format;

pub const PAGE_SIZE: i64 = 9;

#[derive(Clone, Deserialize)]
pub struct DeliveryRow {
    pub id: i64,
    pub order_id: i64,
    pub carrier_company: Option<String>,
    /// `assigned`, `in_transit`, `delivered` or `failed`.
    pub status: String,
    pub promised_at: Option<String>,
    pub delivered_at: Option<String>,
    pub distance_km: Option<String>,
    pub delay_reason: Option<String>,
    /// An alert says it risks being late.
    pub delay_alert: bool,
    pub client_name: String,
    pub governorate: String,
}

#[derive(Clone, Deserialize)]
pub struct DeliveryPage {
    pub items: Vec<DeliveryRow>,
    pub total: i64,
}

/// Number beside each tab.
#[derive(Clone, Deserialize)]
pub struct DeliveryCounts {
    pub in_progress: i64,
    pub to_assign: i64,
    pub delivered_today: i64,
    pub failed: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tab {
    #[default]
    InProgress,
    ToAssign,
    DeliveredToday,
    Failed,
}

impl Tab {
    pub const ALL: [Self; 4] = [
        Self::InProgress,
        Self::ToAssign,
        Self::DeliveredToday,
        Self::Failed,
    ];

    /// Value of `?onglet=` in the address of the page.
    pub fn slug(self) -> &'static str {
        match self {
            Self::InProgress => "en-cours",
            Self::ToAssign => "a-affecter",
            Self::DeliveredToday => "livrees",
            Self::Failed => "echecs",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tab| tab.slug() == slug)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::InProgress => "En cours",
            Self::ToAssign => "À affecter",
            Self::DeliveredToday => "Livrées aujourd'hui",
            Self::Failed => "Échecs",
        }
    }

    /// Said when there is nothing in the tab.
    pub fn empty(self) -> &'static str {
        match self {
            Self::InProgress => "Aucune livraison en cours.",
            Self::ToAssign => "Aucune commande à affecter.",
            Self::DeliveredToday => "Aucune livraison arrivée aujourd'hui.",
            Self::Failed => "Aucune livraison en échec.",
        }
    }

    pub fn count(self, counts: &DeliveryCounts) -> i64 {
        match self {
            Self::InProgress => counts.in_progress,
            Self::ToAssign => counts.to_assign,
            Self::DeliveredToday => counts.delivered_today,
            Self::Failed => counts.failed,
        }
    }

    /// Address of the page on this tab, with the order to assign if chosen.
    pub fn address(self, order: Option<i64>) -> String {
        let tab = format!("/admin/livraisons?onglet={}", self.slug());
        match order {
            Some(id) => format!("{tab}&commande={id}"),
            None => tab,
        }
    }
}

/// State of a delivery.
pub fn status_name(status: &str) -> &str {
    match status {
        "assigned" => "Assignée",
        "in_transit" => "En route",
        "delivered" => "Livrée",
        "failed" => "Échec",
        other => other,
    }
}

fn reason_name(reason: &str) -> &str {
    match reason {
        "trafic" => "Trafic",
        "meteo" => "Météo",
        "client_absent" => "Client absent",
        "adresse_incorrecte" => "Adresse incorrecte",
        "panne" => "Panne",
        "autre" => "Autre motif",
        other => other,
    }
}

/// `"Sfax · 3,1 km"`
pub fn destination(governorate: &str, distance_km: Option<&str>) -> String {
    match distance_km {
        Some(km) => {
            let km = km.strip_suffix(".0").unwrap_or(km).replace('.', ",");
            format!("{governorate} · {km} km")
        }
        None => governorate.to_owned(),
    }
}

/// Up to the seconds: dates of the backend may or may not have fractions.
fn seconds(date: &str) -> &str {
    date.get(..19).unwrap_or(date)
}

/// What the "Promise" column says, with the class that colors it.
pub fn promise(row: &DeliveryRow, now: &str) -> (String, &'static str) {
    let promised = row.promised_at.as_deref();
    match row.status.as_str() {
        "failed" => {
            let reason = row.delay_reason.as_deref().map_or("Échec", reason_name);
            (reason.to_owned(), "late")
        }
        "delivered" => {
            let arrived = row.delivered_at.as_deref();
            let late = promised
                .zip(arrived)
                .is_some_and(|(promised, arrived)| seconds(arrived) > seconds(promised));
            let hour = arrived.and_then(format::time).unwrap_or_default();
            match (late, promised) {
                (_, None) => (hour, ""),
                (true, _) => (format!("{hour} · en retard"), "late"),
                (false, _) => (format!("{hour} · à l'heure"), "on-time"),
            }
        }
        _ => {
            let Some(promised) = promised else {
                return ("—".to_owned(), "");
            };
            let day = if format::days_until(promised, now) == Some(0) {
                "Auj.".to_owned()
            } else {
                format::short_day(promised).unwrap_or_default()
            };
            let hour = format::time(promised).unwrap_or_default();
            let class = if seconds(promised) < seconds(now) {
                "late"
            } else {
                ""
            };
            (format!("{day} {hour}"), class)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-12-01T09:00:00.000Z";

    fn row(status: &str, promised: &str, delivered: Option<&str>) -> DeliveryRow {
        DeliveryRow {
            id: 1,
            order_id: 2,
            carrier_company: None,
            status: status.to_owned(),
            promised_at: Some(promised.to_owned()),
            delivered_at: delivered.map(str::to_owned),
            distance_km: None,
            delay_reason: Some("client_absent".to_owned()),
            delay_alert: false,
            client_name: String::new(),
            governorate: String::new(),
        }
    }

    #[test]
    fn reads_the_tab_of_an_address() {
        for tab in Tab::ALL {
            assert_eq!(Tab::from_slug(tab.slug()), Some(tab));
        }
        assert_eq!(
            Tab::ToAssign.address(Some(7)),
            "/admin/livraisons?onglet=a-affecter&commande=7"
        );
    }

    #[test]
    fn writes_the_destination() {
        assert_eq!(destination("Sfax", Some("3.1")), "Sfax · 3,1 km");
        assert_eq!(destination("Gabès", Some("142.0")), "Gabès · 142 km");
        assert_eq!(destination("Tunis", None), "Tunis");
    }

    #[test]
    fn tells_whether_a_promise_is_kept() {
        let said = |status, promised, delivered| promise(&row(status, promised, delivered), NOW);
        assert_eq!(
            said("assigned", "2026-12-01T17:00:00Z", None),
            ("Auj. 18:00".to_owned(), "")
        );
        assert_eq!(
            said("in_transit", "2026-11-28T17:00:00Z", None),
            ("28 nov. 18:00".to_owned(), "late")
        );
        assert_eq!(
            said(
                "delivered",
                "2026-12-01T10:00:00Z",
                Some("2026-12-01T09:42:10.5Z")
            ),
            ("10:42 · à l'heure".to_owned(), "on-time")
        );
        assert_eq!(
            said(
                "delivered",
                "2026-12-01T09:00:00Z",
                Some("2026-12-01T09:42:00Z")
            )
            .1,
            "late"
        );
        assert_eq!(
            said("failed", "2026-12-01T09:00:00Z", None).0,
            "Client absent"
        );
    }
}
