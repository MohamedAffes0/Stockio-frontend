//! What the form of a promotion sends, and what it checks before.

use serde::Serialize;

use crate::format;

/// Tunisia has no daylight saving time: its offset is always one hour.
const OFFSET: &str = "+01:00";

#[derive(Serialize)]
pub struct PromotionInput {
    pub product_id: i64,
    pub discount_percent: String,
    pub starts_at: String,
    pub ends_at: String,
}

/// The product chosen: its id and how it is named.
pub type Chosen = (i64, String);

/// Checks the fields; the promotion lasts from the start of the first day to
/// the end of the last one, in Tunisian time.
pub fn build(
    product: Option<i64>,
    percent: &str,
    first_day: &str,
    last_day: &str,
) -> Result<PromotionInput, &'static str> {
    let product_id = product.ok_or("Choisissez un produit.")?;
    let discount_percent = percentage(percent).ok_or("Indiquez une remise entre 0,01 et 100 %.")?;
    if first_day.is_empty() || last_day.is_empty() {
        return Err("Indiquez le premier et le dernier jour.");
    }
    // Days are written `2026-12-07`: they compare as text.
    if last_day < first_day {
        return Err("Le dernier jour précède le premier.");
    }
    Ok(PromotionInput {
        product_id,
        discount_percent,
        starts_at: format!("{first_day}T00:00:00{OFFSET}"),
        ends_at: format!("{last_day}T23:59:59{OFFSET}"),
    })
}

/// `"12,5"` becomes `"12.5"`: above 0, 100 at most, two decimals at most.
fn percentage(text: &str) -> Option<String> {
    let text = text.trim().replace(',', ".");
    let decimals = text
        .split_once('.')
        .map_or(0, |(_, decimals)| decimals.len());
    let digits =
        text.chars().all(|c| c.is_ascii_digit() || c == '.') && text.matches('.').count() <= 1;
    if !digits || decimals > 2 {
        return None;
    }
    // In thousandths: 1 is 0.01 %.
    let value = format::thousandths(&text)?;
    (10..=100_000).contains(&value).then_some(text)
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

/// The Tunisian day of a moment, as a date field holds it.
pub fn day_text(moment: &str) -> String {
    format::tunisian_iso_day(moment).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_the_fields() {
        let check = |percent, from, to| build(Some(1), percent, from, to).is_ok();
        assert!(check("15", "2026-12-01", "2026-12-01"));
        assert!(check("12,5", "2026-12-01", "2026-12-07"));
        assert!(check("100", "2026-12-01", "2026-12-07"));
        assert!(!check("0", "2026-12-01", "2026-12-07"));
        assert!(!check("100,5", "2026-12-01", "2026-12-07"));
        assert!(!check("10,005", "2026-12-01", "2026-12-07"));
        assert!(!check("dix", "2026-12-01", "2026-12-07"));
        assert!(!check("15", "2026-12-08", "2026-12-07"));
        assert!(!check("15", "", "2026-12-07"));
        assert!(build(None, "15", "2026-12-01", "2026-12-07").is_err());
    }

    #[test]
    fn covers_whole_tunisian_days() {
        let input = build(Some(7), "12,5", "2026-12-01", "2026-12-07").unwrap();
        assert_eq!(input.discount_percent, "12.5");
        assert_eq!(input.starts_at, "2026-12-01T00:00:00+01:00");
        assert_eq!(input.ends_at, "2026-12-07T23:59:59+01:00");
    }

    #[test]
    fn writes_a_promotion_in_the_fields() {
        assert_eq!(percent_text("25.00"), "25");
        assert_eq!(percent_text("7.50"), "7.5");
        assert_eq!(day_text("2026-11-30T23:30:00Z"), "2026-12-01");
    }
}
