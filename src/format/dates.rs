//! Dates sent by the backend, written in French.

use super::moment::{MONTHS, tunisian};

/// `"2026-11-30T23:32:00Z"` becomes `"1 décembre à 00:32"`. Unreadable dates
/// are kept as sent.
pub fn tunisian_date_time(date: &str) -> String {
    let Some(at) = tunisian(date) else {
        return date.to_owned();
    };
    format!("{} à {}", at.day_name(), at.clock())
}

/// `"2026-11-29T08:00:00Z"` becomes `"29 nov. 2026"`.
pub fn short_date(date: &str) -> String {
    let Some(at) = tunisian(date) else {
        return date.to_owned();
    };
    format!("{} {} {}", at.day, at.short_month(), at.year)
}

/// `"5 déc."`, in Tunisian time.
pub fn short_day(date: &str) -> Option<String> {
    tunisian(date).map(|at| format!("{} {}", at.day, at.short_month()))
}

/// Calendar days from `now` to `date`, in Tunisian time.
pub fn days_until(date: &str, now: &str) -> Option<i64> {
    Some(tunisian(date)?.day_number() - tunisian(now)?.day_number())
}

/// The Tunisian day of a moment: `"2026-11-29"`.
pub fn tunisian_iso_day(date: &str) -> Option<String> {
    tunisian(date).map(|at| format!("{:04}-{:02}-{:02}", at.year, at.month, at.day))
}

/// `"4 novembre"`, in Tunisian time.
pub fn tunisian_day(date: &str) -> Option<String> {
    tunisian(date).map(|at| at.day_name())
}

/// `"15:10"`, in Tunisian time.
pub fn time(date: &str) -> Option<String> {
    tunisian(date).map(|at| at.clock())
}

/// A step of an order seen at `now`: `"Aujourd'hui, 13:15"` or `"21 nov., 10:12"`.
pub fn stamp(date: &str, now: &str) -> Option<String> {
    let (at, today) = (tunisian(date)?, tunisian(now)?);
    let day = if at.same_day(&today) {
        "Aujourd'hui".to_owned()
    } else {
        format!("{} {}", at.day, at.short_month())
    };
    Some(format!("{day}, {}", at.clock()))
}

/// The day of `date` seen at `now`: `"aujourd'hui"` or `"le 3 décembre"`.
pub fn day_from(date: &str, now: &str) -> Option<String> {
    let (at, today) = (tunisian(date)?, tunisian(now)?);
    Some(if at.same_day(&today) {
        "aujourd'hui".to_owned()
    } else {
        format!("le {}", at.day_name())
    })
}

/// When a delivery is expected, seen at `now`:
/// `"aujourd'hui avant 18:00"` or `"le 3 décembre avant 18:00"`.
pub fn deadline(promised: &str, now: &str) -> Option<String> {
    let (day, hour) = (day_from(promised, now)?, time(promised)?);
    Some(format!("{day} avant {hour}"))
}

/// `"2026-12-07T..."` becomes `"7 décembre"`; unreadable dates are kept as sent.
pub fn day_month(date: &str) -> String {
    let parsed = || {
        let month: usize = date.get(5..7)?.parse().ok()?;
        let day: u8 = date.get(8..10)?.parse().ok()?;
        let name = MONTHS.get(month.checked_sub(1)?)?;
        Some(format!("{day} {name}"))
    };
    parsed().unwrap_or_else(|| date.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_dates_in_tunisian_time() {
        let local = tunisian_date_time;
        assert_eq!(local("2026-11-30T13:32:05Z"), "30 novembre à 14:32");
        assert_eq!(local("2026-11-30T23:05:00Z"), "1 décembre à 00:05");
        assert_eq!(local("2028-02-28T23:00:00Z"), "29 février à 00:00");
        assert_eq!(local("bientôt"), "bientôt");
    }

    #[test]
    fn writes_short_dates() {
        assert_eq!(short_date("2026-11-29T08:00:00Z"), "29 nov. 2026");
        assert_eq!(short_date("2026-12-31T23:30:00Z"), "1 janv. 2027");
        assert_eq!(short_date("2026-05-02T10:00:00Z"), "2 mai 2026");
    }

    #[test]
    fn tells_when_a_delivery_is_expected() {
        let now = "2026-11-30T08:00:00Z";
        let expected = |date| deadline(date, now).unwrap();
        assert_eq!(expected("2026-11-30T17:00:00Z"), "aujourd'hui avant 18:00");
        assert_eq!(
            expected("2026-12-03T17:00:00Z"),
            "le 3 décembre avant 18:00"
        );
        assert_eq!(deadline("bientôt", now), None);
    }

    #[test]
    fn stamps_the_steps_of_an_order() {
        let now = "2026-11-21T14:00:00Z";
        let at = |date| stamp(date, now).unwrap();
        assert_eq!(at("2026-11-21T12:15:00Z"), "Aujourd'hui, 13:15");
        assert_eq!(at("2026-11-19T09:12:00Z"), "19 nov., 10:12");
        assert_eq!(tunisian_day("2026-11-03T23:30:00Z").unwrap(), "4 novembre");
    }

    #[test]
    fn counts_the_calendar_days_left() {
        let now = "2026-11-29T22:00:00Z";
        let left = |date| days_until(date, now).unwrap();
        assert_eq!(left("2026-11-29T22:30:00Z"), 0);
        assert_eq!(left("2026-11-30T23:30:00Z"), 2);
        assert_eq!(left("2026-12-05T12:00:00Z"), 6);
        assert_eq!(left("2027-11-29T12:00:00Z"), 365);
        assert_eq!(
            days_until("2028-03-01T12:00:00Z", "2028-02-28T12:00:00Z"),
            Some(2)
        );
        assert_eq!(short_day("2026-12-05T12:00:00Z").unwrap(), "5 déc.");
    }

    #[test]
    fn writes_the_day_and_month() {
        assert_eq!(day_month("2026-12-07T22:00:00Z"), "7 décembre");
        assert_eq!(day_month("bientôt"), "bientôt");
    }
}
