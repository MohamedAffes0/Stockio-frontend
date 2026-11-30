//! Clients a coupon would bring back.

use serde::Deserialize;

/// Asked from the backend, so that those left out can be replaced.
pub const MAX_CANDIDATES: usize = 500;

#[derive(Clone, PartialEq, Deserialize)]
pub struct Candidate {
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
    /// Most responsive first.
    pub items: Vec<Candidate>,
}

/// What the coupon gives; the scores depend on it.
#[derive(Clone, Copy)]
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

/// Those who do not have an open coupon yet, in the same order.
pub fn eligible(items: Vec<Candidate>) -> Vec<Candidate> {
    items.into_iter().filter(|c| !c.has_open_coupon).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_out_the_clients_who_have_a_coupon() {
        let candidate = |full_name: &str, has_open_coupon| Candidate {
            full_name: full_name.to_owned(),
            email: "client@exemple.tn".to_owned(),
            has_open_coupon,
            uplift_score: 0.25,
            p_treated: 0.5,
            p_control: 0.25,
            recency_days: 30,
        };
        let kept = eligible(vec![candidate("Amira", true), candidate("Sami", false)]);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].full_name, "Sami");
    }
}
