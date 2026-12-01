//! What the form of a coupon sends, and what it checks before.

use serde::Serialize;

use crate::format;

/// Tunisia has no daylight saving time: its offset is always one hour.
const OFFSET: &str = "+01:00";

#[derive(Serialize)]
pub struct CouponInput {
    pub code: String,
    pub discount_percent: String,
    pub min_order_amount: String,
    pub starts_at: String,
    pub ends_at: String,
    /// `null` for a general coupon.
    pub client_id: Option<i64>,
}

/// Checks the fields; the coupon runs from midnight of the first day to the
/// last second of the last one, in Tunisian time.
pub fn build(
    code: &str,
    percent: &str,
    minimum: &str,
    first_day: &str,
    last_day: &str,
) -> Result<CouponInput, &'static str> {
    let code = normalize_code(code)
        .ok_or("Le code doit contenir 1 à 32 lettres, chiffres, « - » ou « _ ».")?;
    let discount_percent = percentage(percent).ok_or("Indiquez une remise entre 0,01 et 100 %.")?;
    let min_order_amount = amount(minimum).ok_or("Le minimum doit être un montant positif.")?;
    if first_day.is_empty() || last_day.is_empty() {
        return Err("Indiquez le premier et le dernier jour.");
    }
    if last_day < first_day {
        return Err("Le dernier jour précède le premier.");
    }
    Ok(CouponInput {
        code,
        discount_percent,
        min_order_amount,
        starts_at: format!("{first_day}T00:00:00{OFFSET}"),
        ends_at: format!("{last_day}T23:59:59{OFFSET}"),
        client_id: None,
    })
}

/// Upper-cases the code and checks it has only valid characters.
fn normalize_code(code: &str) -> Option<String> {
    let code = code.trim().to_uppercase();
    let valid = (1..=32).contains(&code.len())
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    valid.then_some(code)
}

/// `"12,5"` becomes `"12.5"`: above 0, 100 at most, two decimals at most.
fn percentage(text: &str) -> Option<String> {
    let text = text.trim().replace(',', ".");
    let decimals = text.split_once('.').map_or(0, |(_, d)| d.len());
    let digits =
        text.chars().all(|c| c.is_ascii_digit() || c == '.') && text.matches('.').count() <= 1;
    if !digits || decimals > 2 {
        return None;
    }
    let value = format::thousandths(&text)?;
    (10..=100_000).contains(&value).then_some(text)
}

/// `"80"` becomes `"80.000"`. Empty or `"0"` returns `"0"` (no minimum).
fn amount(text: &str) -> Option<String> {
    let text = text.trim().replace(',', ".");
    if text.is_empty() || text == "0" {
        return Some("0".to_owned());
    }
    // Must be a positive number with at most 3 decimal places.
    let decimals = text.split_once('.').map_or(0, |(_, d)| d.len());
    let digits =
        text.chars().all(|c| c.is_ascii_digit() || c == '.') && text.matches('.').count() <= 1;
    if !digits || decimals > 3 {
        return None;
    }
    let millis = format::thousandths(&text)?;
    (millis >= 0).then_some(text)
}

/// `"25.00"` becomes `"25"`, to write it in a field.
pub fn percent_text(percent: &str) -> String {
    match percent.contains('.') {
        true => percent
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned(),
        false => percent.to_owned(),
    }
}

/// `"80.000"` becomes `"80"`, to write it in a field. `"0"` or `"0.000"` returns `""`.
pub fn amount_text(amount: &str) -> String {
    match format::thousandths(amount) {
        Some(0) | None => String::new(),
        Some(_) => amount
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned(),
    }
}

/// The Tunisian day of a moment, as a date field holds it.
pub fn day_text(moment: &str) -> String {
    format::tunisian_iso_day(moment).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_the_fields() {
        let ok = |c, p, m, f, t| build(c, p, m, f, t).is_ok();
        assert!(ok("ETE27", "10", "", "2026-12-01", "2026-12-31"));
        assert!(ok("A_1-B", "0.01", "80", "2026-12-01", "2026-12-01"));
        assert!(ok("X", "100", "0", "2026-12-01", "2026-12-07"));
        assert!(!ok("", "10", "", "2026-12-01", "2026-12-31"));
        assert!(!ok("A B", "10", "", "2026-12-01", "2026-12-31"));
        assert!(!ok("ETE27", "0", "", "2026-12-01", "2026-12-31"));
        assert!(!ok("ETE27", "100.5", "", "2026-12-01", "2026-12-31"));
        assert!(!ok("ETE27", "10", "", "2026-12-08", "2026-12-07"));
        assert!(!ok("ETE27", "10", "", "", "2026-12-07"));
    }

    #[test]
    fn normalizes_code_to_uppercase() {
        let input = build("ete27", "10", "", "2026-12-01", "2026-12-31").unwrap();
        assert_eq!(input.code, "ETE27");
        assert_eq!(input.discount_percent, "10");
        assert_eq!(input.min_order_amount, "0");
        assert_eq!(input.starts_at, "2026-12-01T00:00:00+01:00");
        assert_eq!(input.ends_at, "2026-12-31T23:59:59+01:00");
        assert_eq!(input.client_id, None);
    }

    #[test]
    fn accepts_a_minimum_amount() {
        let input = build("TEST", "15", "80,5", "2026-12-01", "2026-12-31").unwrap();
        assert_eq!(input.min_order_amount, "80.5");
    }

    #[test]
    fn writes_fields_from_saved_values() {
        assert_eq!(percent_text("10.00"), "10");
        assert_eq!(percent_text("7.50"), "7.5");
        assert_eq!(amount_text("80.000"), "80");
        assert_eq!(amount_text("0.000"), "");
        assert_eq!(day_text("2026-11-30T23:30:00Z"), "2026-12-01");
    }
}
