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

/// A UTC date in Tunisian time, one hour ahead all year:
/// `"2026-11-30T23:32:00Z"` becomes `"1 décembre à 00:32"`. Unreadable dates
/// are kept as sent.
pub fn tunisian_date_time(date: &str) -> String {
    let parsed = || {
        let number = |range: std::ops::Range<usize>| date.get(range)?.parse::<u32>().ok();
        let (year, mut month, mut day) = (number(0..4)?, number(5..7)?, number(8..10)?);
        let (mut hour, minute) = (number(11..13)? + 1, number(14..16)?);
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
            }
        }
        let name = MONTHS.get(month.checked_sub(1)? as usize)?;
        Some(format!("{day} {name} à {hour:02}:{minute:02}"))
    };
    parsed().unwrap_or_else(|| date.to_owned())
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
    fn writes_the_day_and_month() {
        assert_eq!(day_month("2026-12-07T22:00:00Z"), "7 décembre");
        assert_eq!(day_month("bientôt"), "bientôt");
    }
}
