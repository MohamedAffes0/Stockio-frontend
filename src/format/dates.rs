//! Dates sent by the backend, written in French.

const MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// A moment in Tunisian time.
struct Moment {
    year: u32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
}

/// Reads a UTC date; Tunisia is one hour ahead all year.
fn tunisian(date: &str) -> Option<Moment> {
    let number = |range: std::ops::Range<usize>| date.get(range)?.parse::<u32>().ok();
    let (mut year, mut month, mut day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (mut hour, minute) = (number(11..13)? + 1, number(14..16)?);
    if !(1..=12).contains(&month) {
        return None;
    }
    if hour == 24 {
        hour = 0;
        day += 1;
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let length = match month {
            2 => 28 + u32::from(leap),
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if day > length {
            day = 1;
            month = month % 12 + 1;
            year += u32::from(month == 1);
        }
    }
    Some(Moment {
        year,
        month,
        day,
        hour,
        minute,
    })
}

fn month_name(month: u32) -> &'static str {
    MONTHS[month as usize - 1]
}

/// `"2026-11-30T23:32:00Z"` becomes `"1 décembre à 00:32"`. Unreadable dates
/// are kept as sent.
pub fn tunisian_date_time(date: &str) -> String {
    let Some(at) = tunisian(date) else {
        return date.to_owned();
    };
    let name = month_name(at.month);
    format!("{} {name} à {:02}:{:02}", at.day, at.hour, at.minute)
}

/// `"2026-11-29T08:00:00Z"` becomes `"29 nov. 2026"`.
pub fn short_date(date: &str) -> String {
    let Some(at) = tunisian(date) else {
        return date.to_owned();
    };
    let name = match at.month {
        1 => "janv.",
        2 => "févr.",
        4 => "avr.",
        7 => "juil.",
        9 => "sept.",
        10 => "oct.",
        11 => "nov.",
        12 => "déc.",
        other => month_name(other),
    };
    format!("{} {name} {}", at.day, at.year)
}

/// When a delivery is expected, seen at `now`:
/// `"aujourd'hui avant 18:00"` or `"le 3 décembre avant 18:00"`.
pub fn deadline(promised: &str, now: &str) -> Option<String> {
    let (at, today) = (tunisian(promised)?, tunisian(now)?);
    let day = if (at.year, at.month, at.day) == (today.year, today.month, today.day) {
        "aujourd'hui".to_owned()
    } else {
        format!("le {} {}", at.day, month_name(at.month))
    };
    Some(format!("{day} avant {:02}:{:02}", at.hour, at.minute))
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
    fn writes_the_day_and_month() {
        assert_eq!(day_month("2026-12-07T22:00:00Z"), "7 décembre");
        assert_eq!(day_month("bientôt"), "bientôt");
    }
}
