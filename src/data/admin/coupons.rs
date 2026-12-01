//! The coupons as an admin follows them, and the tabs that sort them.

use serde::Deserialize;

use crate::format;

pub const PAGE_SIZE: i64 = 10;

#[derive(Clone, Deserialize)]
pub struct CouponRow {
    pub id: i64,
    pub code: String,
    pub discount_percent: String,
    pub min_order_amount: String,
    pub starts_at: String,
    pub ends_at: String,
    /// `None` for a public coupon.
    pub client_id: Option<i64>,
    pub client_name: Option<String>,
    /// `running`, `scheduled` or `ended`.
    pub state: String,
    pub times_used: i64,
    pub last_used_at: Option<String>,
}

#[derive(Clone, Deserialize)]
pub struct CouponPage {
    pub items: Vec<CouponRow>,
    pub total: i64,
}

/// Number beside each tab.
#[derive(Clone, Deserialize)]
pub struct CouponCounts {
    pub running: i64,
    pub general: i64,
    pub personal: i64,
    pub ended: i64,
    pub personal_used: i64,
}

impl CouponCounts {
    /// `31 utilisés sur 140 pour l'instant`
    pub fn usage(&self) -> String {
        format!(
            "{} utilisés sur {} pour l'instant",
            format::order_number(self.personal_used),
            format::order_number(self.personal)
        )
    }

    /// `140 coupons personnels en cours`
    pub fn personal_title(&self) -> String {
        let plural = if self.personal > 1 { "s" } else { "" };
        format!(
            "{} coupon{plural} personnel{plural} en cours",
            format::order_number(self.personal)
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tab {
    #[default]
    Running,
    General,
    Personal,
    Ended,
}

impl Tab {
    pub const ALL: [Self; 4] = [Self::Running, Self::General, Self::Personal, Self::Ended];

    /// Value of `?onglet=` in the address of the page.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Running => "en-cours",
            Self::General => "generaux",
            Self::Personal => "personnels",
            Self::Ended => "termines",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tab| tab.slug() == slug)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Running => "En cours",
            Self::General => "Généraux",
            Self::Personal => "Personnels",
            Self::Ended => "Terminés",
        }
    }

    /// Value of `tab` in the backend.
    pub fn query(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::General => "general",
            Self::Personal => "personal",
            Self::Ended => "ended",
        }
    }

    /// Said when there is nothing in the tab.
    pub fn empty(self) -> &'static str {
        match self {
            Self::Running => "Aucun coupon en cours.",
            Self::General => "Aucun coupon général.",
            Self::Personal => "Aucun coupon personnel.",
            Self::Ended => "Aucun coupon terminé.",
        }
    }

    pub fn count(self, counts: &CouponCounts) -> i64 {
        match self {
            Self::Running => counts.running,
            Self::General => counts.general,
            Self::Personal => counts.personal,
            Self::Ended => counts.ended,
        }
    }

    pub fn address(self) -> String {
        format!("/admin/coupons?onglet={}", self.slug())
    }
}

/// `"Général · tous les clients"`, `"Personnel · Amira Mansouri"`.
pub fn target(coupon: &CouponRow) -> String {
    match (&coupon.client_id, &coupon.client_name) {
        (None, _) => "Général · tous les clients".to_owned(),
        (Some(_), Some(name)) => format!("Personnel · {name}"),
        (Some(id), None) => format!("Personnel · client {id}"),
    }
}

/// `"100,000"`: the column heading says the currency. `"—"` without minimum.
pub fn minimum(coupon: &CouponRow) -> String {
    match format::thousandths(&coupon.min_order_amount) {
        Some(0) | None => "—".to_owned(),
        Some(_) => format::price(&coupon.min_order_amount).replace(" TND", ""),
    }
}

/// `"1 → 31 déc."` within a month, `"5 nov. → 5 déc."` across two, in
/// Tunisian time.
pub fn period(coupon: &CouponRow) -> String {
    let day = |date: &str| format::short_day(date).unwrap_or_else(|| date.to_owned());
    let (start, end) = (day(&coupon.starts_at), day(&coupon.ends_at));
    match (start.split_once(' '), end.split_once(' ')) {
        (Some((first, month)), Some((_, last))) if month == last => {
            format!("{first} → {end}")
        }
        _ => format!("{start} → {end}"),
    }
}

/// What the status column says of a coupon.
pub fn status(coupon: &CouponRow) -> &'static str {
    match coupon.state.as_str() {
        "scheduled" => "Programmée",
        "ended" => "Terminée",
        _ => "En cours",
    }
}

/// `"412 utilisations"`, `"Non utilisé"`, `"Utilisé le 12 nov."`, or `"—"` for
/// a public coupon nobody used yet.
pub fn usage(coupon: &CouponRow) -> String {
    if coupon.client_id.is_none() {
        return match coupon.times_used {
            0 => "—".to_owned(),
            1 => "1 utilisation".to_owned(),
            count => format!("{} utilisations", format::order_number(count)),
        };
    }
    match coupon
        .last_used_at
        .as_deref()
        .filter(|_| coupon.times_used > 0)
    {
        Some(date) => format!(
            "Utilisé le {}",
            format::short_day(date).unwrap_or_else(|| date.to_owned())
        ),
        None => "Non utilisé".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coupon() -> CouponRow {
        CouponRow {
            id: 1,
            code: "NOV26".to_owned(),
            discount_percent: "8.00".to_owned(),
            min_order_amount: "80.000".to_owned(),
            starts_at: "2026-11-30T23:00:00Z".to_owned(),
            ends_at: "2026-12-30T20:59:00Z".to_owned(),
            client_id: None,
            client_name: None,
            state: "running".to_owned(),
            times_used: 412,
            last_used_at: None,
        }
    }

    fn personal() -> CouponRow {
        CouponRow {
            client_id: Some(7),
            client_name: Some("Amira Mansouri".to_owned()),
            times_used: 0,
            ..coupon()
        }
    }

    #[test]
    fn finds_a_tab_by_its_address() {
        for tab in Tab::ALL {
            assert_eq!(Tab::from_slug(tab.slug()), Some(tab));
        }
        assert_eq!(Tab::from_slug("autre"), None);
        assert_eq!(Tab::default(), Tab::Running);
    }

    #[test]
    fn names_the_target_and_the_minimum() {
        assert_eq!(target(&coupon()), "Général · tous les clients");
        assert_eq!(target(&personal()), "Personnel · Amira Mansouri");
        assert_eq!(minimum(&coupon()), "80,000");
        let free = CouponRow {
            min_order_amount: "0.000".to_owned(),
            ..coupon()
        };
        assert_eq!(minimum(&free), "—");
    }

    #[test]
    fn writes_the_period_with_one_month_or_two() {
        let within = CouponRow {
            starts_at: "2026-11-30T23:00:00Z".to_owned(),
            ends_at: "2026-12-31T20:59:00Z".to_owned(),
            ..coupon()
        };
        assert_eq!(period(&within), "1 → 31 déc.");
        let across = CouponRow {
            starts_at: "2026-11-05T08:00:00Z".to_owned(),
            ends_at: "2026-12-05T20:59:00Z".to_owned(),
            ..coupon()
        };
        assert_eq!(period(&across), "5 nov. → 5 déc.");
    }

    #[test]
    fn says_how_a_coupon_was_used() {
        assert_eq!(usage(&coupon()), "412 utilisations");
        let unused = CouponRow {
            times_used: 0,
            ..coupon()
        };
        assert_eq!(usage(&unused), "—");
        assert_eq!(usage(&personal()), "Non utilisé");
        let used = CouponRow {
            times_used: 1,
            last_used_at: Some("2026-11-12T10:00:00Z".to_owned()),
            ..personal()
        };
        assert_eq!(usage(&used), "Utilisé le 12 nov.");
    }

    #[test]
    fn counts_the_personal_coupons() {
        let counts = CouponCounts {
            running: 143,
            general: 3,
            personal: 140,
            ended: 4612,
            personal_used: 31,
        };
        assert_eq!(counts.personal_title(), "140 coupons personnels en cours");
        assert_eq!(counts.usage(), "31 utilisés sur 140 pour l'instant");
        assert_eq!(Tab::Ended.count(&counts), 4612);
    }
}
