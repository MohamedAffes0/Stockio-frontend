//! Clients a coupon would bring back, and the campaign created for them.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// Asked from the backend, so that those left out can be replaced.
pub const MAX_CANDIDATES: usize = 500;
/// Largest minimum order the backend accepts, in TND.
const MAX_MINIMUM: u32 = 1_000_000;

#[derive(Clone, PartialEq, Deserialize)]
pub struct Candidate {
    pub client_id: i64,
    pub full_name: String,
    pub email: String,
    /// Already has an unused personal coupon that has not ended.
    pub has_open_coupon: bool,
    /// Gain of probability brought by the coupon, from -1 to 1.
    pub uplift_score: f64,
    pub p_treated: f64,
    pub p_control: f64,
    pub recency_days: i64,
}

#[derive(Clone, Deserialize)]
pub struct Candidates {
    pub model_version: String,
    /// `false` for an offer never seen in training.
    pub known_offer: bool,
    /// Most responsive first.
    pub items: Vec<Candidate>,
}

/// What the coupon gives; the scores depend on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offer {
    /// Percent, from 1 to 100.
    pub discount: u32,
    /// Whole TND.
    pub minimum: u32,
}

impl Default for Offer {
    fn default() -> Self {
        Self {
            discount: 10,
            minimum: 60,
        }
    }
}

impl Offer {
    /// `None` unless both fields are whole numbers the backend accepts.
    pub fn read(discount: &str, minimum: &str) -> Option<Self> {
        let discount = discount.trim().parse().ok()?;
        let minimum = minimum.trim().parse().ok()?;
        ((1..=100).contains(&discount) && minimum <= MAX_MINIMUM)
            .then_some(Self { discount, minimum })
    }
}

/// Those who do not have an open coupon yet, in the same order.
pub fn eligible(items: Vec<Candidate>) -> Vec<Candidate> {
    items.into_iter().filter(|c| !c.has_open_coupon).collect()
}

#[derive(Debug, PartialEq)]
pub struct Selection {
    pub ids: Vec<i64>,
    /// Orders expected on top, as the sum of the gains.
    pub gain: f64,
}

/// The `count` first clients, without those the admin unchecked.
pub fn selection(eligible: &[Candidate], count: usize, excluded: &HashSet<i64>) -> Selection {
    let chosen: Vec<_> = eligible
        .iter()
        .take(count)
        .filter(|c| !excluded.contains(&c.client_id))
        .collect();
    Selection {
        gain: chosen.iter().map(|c| c.uplift_score).sum(),
        ids: chosen.iter().map(|c| c.client_id).collect(),
    }
}

/// Start of the codes: each client gets `<prefix>-<client id>`.
pub fn valid_prefix(prefix: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    (1..=20).contains(&prefix.len()) && prefix.chars().all(allowed)
}

/// Body of `POST /coupons/campaigns`.
#[derive(Serialize)]
pub struct CampaignInput {
    pub client_ids: Vec<i64>,
    pub code_prefix: String,
    pub discount_percent: String,
    pub min_order_amount: String,
    pub starts_at: String,
    pub ends_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(client_id: i64, uplift_score: f64, has_open_coupon: bool) -> Candidate {
        Candidate {
            client_id,
            full_name: "Client".to_owned(),
            email: "client@exemple.tn".to_owned(),
            has_open_coupon,
            uplift_score,
            p_treated: 0.5,
            p_control: 0.25,
            recency_days: 30,
        }
    }

    #[test]
    fn replaces_the_clients_who_have_a_coupon() {
        let all = vec![
            candidate(1, 0.5, false),
            candidate(2, 0.4, true),
            candidate(3, 0.25, false),
            candidate(4, 0.125, false),
        ];
        let kept = eligible(all);
        let chosen = selection(&kept, 2, &HashSet::new());
        assert_eq!((chosen.ids, chosen.gain), (vec![1, 3], 0.75));
        // An unchecked client is not replaced.
        let chosen = selection(&kept, 2, &HashSet::from([1]));
        assert_eq!((chosen.ids, chosen.gain), (vec![3], 0.25));
    }

    #[test]
    fn reads_the_offer_of_the_form() {
        let offer = |discount, minimum| Offer { discount, minimum };
        assert_eq!(Offer::read(" 15 ", "0"), Some(offer(15, 0)));
        for (discount, minimum) in [("0", "0"), ("101", "0"), ("10,5", "0"), ("10", "")] {
            assert_eq!(Offer::read(discount, minimum), None);
        }
    }

    #[test]
    fn checks_the_prefix_of_the_codes() {
        assert!(valid_prefix("RETOUR-261201"));
        assert!(!valid_prefix(""));
        assert!(!valid_prefix("A B"));
        assert!(!valid_prefix("A".repeat(21).as_str()));
    }
}
