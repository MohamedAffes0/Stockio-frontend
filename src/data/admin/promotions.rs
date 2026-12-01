//! The promotions as an admin follows them, and the tabs that sort them.

use serde::Deserialize;

use crate::format;

pub const PAGE_SIZE: i64 = 10;

#[derive(Clone, Deserialize)]
pub struct PromotionRow {
    pub id: i64,
    pub product_id: i64,
    pub product_name: String,
    pub product_sku: String,
    pub product_image: Option<String>,
    pub unit_price: String,
    pub promo_price: String,
    pub discount_percent: String,
    pub starts_at: String,
    pub ends_at: String,
}

#[derive(Clone, Deserialize)]
pub struct PromotionPage {
    pub items: Vec<PromotionRow>,
    pub total: i64,
}

/// Number beside each tab.
#[derive(Clone, Deserialize)]
pub struct PromotionCounts {
    pub running: i64,
    pub scheduled: i64,
    pub ended: i64,
}

impl PromotionCounts {
    /// `41 en cours · 12 programmées · une remise par produit et par période`
    pub fn summary(&self) -> String {
        format!(
            "{} en cours · {} programmées · une remise par produit et par période",
            format::order_number(self.running),
            format::order_number(self.scheduled)
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tab {
    #[default]
    Running,
    Scheduled,
    Ended,
}

impl Tab {
    pub const ALL: [Self; 3] = [Self::Running, Self::Scheduled, Self::Ended];

    /// Value of `?onglet=` in the address of the page.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Running => "en-cours",
            Self::Scheduled => "programmees",
            Self::Ended => "terminees",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tab| tab.slug() == slug)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Running => "En cours",
            Self::Scheduled => "Programmées",
            Self::Ended => "Terminées",
        }
    }

    /// Value of `state` in the backend.
    pub fn state(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Scheduled => "scheduled",
            Self::Ended => "ended",
        }
    }

    /// What the status column says of a promotion of this tab.
    pub fn status(self) -> &'static str {
        match self {
            Self::Running => "En cours",
            Self::Scheduled => "Programmée",
            Self::Ended => "Terminée",
        }
    }

    /// Said when there is nothing in the tab.
    pub fn empty(self) -> &'static str {
        match self {
            Self::Running => "Aucune promotion en cours.",
            Self::Scheduled => "Aucune promotion programmée.",
            Self::Ended => "Aucune promotion terminée.",
        }
    }

    pub fn count(self, counts: &PromotionCounts) -> i64 {
        match self {
            Self::Running => counts.running,
            Self::Scheduled => counts.scheduled,
            Self::Ended => counts.ended,
        }
    }

    pub fn address(self) -> String {
        format!("/admin/promotions?onglet={}", self.slug())
    }
}

/// `"310,000 → 232,500"`: the column heading says the currency.
pub fn prices(promotion: &PromotionRow) -> String {
    let amount = |price: &str| format::price(price).replace(" TND", "");
    format!(
        "{} → {}",
        amount(&promotion.unit_price),
        amount(&promotion.promo_price)
    )
}

/// `"22 nov. → 7 déc."`, in Tunisian time.
pub fn period(promotion: &PromotionRow) -> String {
    let day = |date: &str| format::short_day(date).unwrap_or_else(|| date.to_owned());
    format!(
        "{} → {}",
        day(&promotion.starts_at),
        day(&promotion.ends_at)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn promotion() -> PromotionRow {
        PromotionRow {
            id: 1,
            product_id: 2,
            product_name: "Écouteurs".to_owned(),
            product_sku: "ELE-0389".to_owned(),
            product_image: None,
            unit_price: "310.000".to_owned(),
            promo_price: "232.5".to_owned(),
            discount_percent: "25.00".to_owned(),
            starts_at: "2026-11-22T08:00:00Z".to_owned(),
            ends_at: "2026-12-07T20:59:00Z".to_owned(),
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
    fn writes_the_prices_and_the_period() {
        let promotion = promotion();
        assert_eq!(prices(&promotion), "310,000 → 232,500");
        assert_eq!(period(&promotion), "22 nov. → 7 déc.");
    }

    #[test]
    fn says_what_is_running_and_planned() {
        let counts = PromotionCounts {
            running: 41,
            scheduled: 12,
            ended: 1180,
        };
        assert_eq!(
            counts.summary(),
            "41 en cours · 12 programmées · une remise par produit et par période"
        );
        assert_eq!(Tab::Ended.count(&counts), 1180);
    }
}
