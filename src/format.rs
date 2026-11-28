//! French display of the values sent by the backend. Amounts stay text: they are
//! never turned into floats.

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

/// `"37.8"` becomes `"37,800 TND"`.
pub fn price(amount: &str) -> String {
    let (units, millimes) = amount.split_once('.').unwrap_or((amount, ""));
    format!("{units},{millimes:0<3} TND")
}

/// `"20.00"` becomes `"20 %"`, `"7.50"` becomes `"7,5 %"`.
pub fn percent(value: &str) -> String {
    let value = match value.contains('.') {
        true => value.trim_end_matches('0').trim_end_matches('.'),
        false => value,
    };
    format!("{} %", value.replace('.', ","))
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

/// `"Amira Mansouri"` becomes `"AM"`: first and last words.
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next();
    first
        .into_iter()
        .chain(words.next_back())
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_prices_with_three_decimals() {
        assert_eq!(price("37.8"), "37,800 TND");
        assert_eq!(price("4.950"), "4,950 TND");
        assert_eq!(price("150"), "150,000 TND");
    }

    #[test]
    fn drops_useless_zeros_of_percentages() {
        assert_eq!(percent("20.00"), "20 %");
        assert_eq!(percent("7.50"), "7,5 %");
        assert_eq!(percent("100"), "100 %");
    }

    #[test]
    fn takes_the_initials_of_the_first_and_last_names() {
        assert_eq!(initials("Amira Mansouri"), "AM");
        assert_eq!(initials("amel ben ali"), "AA");
        assert_eq!(initials("Élyès"), "É");
        assert_eq!(initials("  "), "");
    }

    #[test]
    fn writes_the_day_and_month() {
        assert_eq!(day_month("2026-12-07T22:00:00Z"), "7 décembre");
        assert_eq!(day_month("bientôt"), "bientôt");
    }
}
