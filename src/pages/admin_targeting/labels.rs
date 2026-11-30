//! French figures of the ranking.

/// `il y a 48 jours`.
pub fn recency(days: i64) -> String {
    match days {
        ..=0 => "aujourd'hui".to_owned(),
        1 => "hier".to_owned(),
        _ => format!("il y a {days} jours"),
    }
}

/// `34 %` for 0.34.
pub fn probability(value: f64) -> String {
    format!("{:.0} %", value * 100.0)
}

/// `+27,0 pts` for 0.27.
pub fn points(uplift: f64) -> String {
    format!("{:+.1} pts", uplift * 100.0)
        .replace('.', ",")
        .replace('-', "−")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_figures_in_french() {
        assert_eq!(recency(48), "il y a 48 jours");
        assert_eq!(
            (recency(1).as_str(), recency(0).as_str()),
            ("hier", "aujourd'hui")
        );
        assert_eq!(probability(0.337), "34 %");
        assert_eq!(points(0.27), "+27,0 pts");
        assert_eq!(points(-0.031), "−3,1 pts");
    }
}
