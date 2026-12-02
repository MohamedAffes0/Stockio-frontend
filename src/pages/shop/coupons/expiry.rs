//! Until when a coupon can be used.

use crate::format;

/// From this number of days left, the end is only a date.
const SOON: i64 = 7;

/// The sentence, and whether the end is close.
pub fn expiry(ends_at: &str, now: &str) -> Option<(String, bool)> {
    let days = format::days_until(ends_at, now)?;
    if days > SOON {
        let day = format::tunisian_day(ends_at)?;
        return Some((format!("Jusqu'au {day}"), false));
    }
    let left = match days {
        ..=0 => "aujourd'hui".to_owned(),
        1 => "demain".to_owned(),
        _ => format!("dans {days} jours"),
    };
    Some((
        format!("Expire {left} · {}", format::short_day(ends_at)?),
        true,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warns_when_the_end_is_close() {
        let now = "2026-11-29T09:00:00Z";
        let said = |date| expiry(date, now).unwrap();
        assert_eq!(
            said("2026-12-05T12:00:00Z"),
            ("Expire dans 6 jours · 5 déc.".to_owned(), true)
        );
        assert_eq!(said("2026-11-30T12:00:00Z").0, "Expire demain · 30 nov.");
        assert_eq!(
            said("2026-11-29T20:00:00Z").0,
            "Expire aujourd'hui · 29 nov."
        );
        assert_eq!(
            said("2026-12-31T12:00:00Z"),
            ("Jusqu'au 31 décembre".to_owned(), false)
        );
    }
}
