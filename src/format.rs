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

fn counted(count: u64, word: &str) -> String {
    let plural = if count > 1 { "s" } else { "" };
    format!("{count} {word}{plural}")
}

/// `1 produit`, `755 produits`.
pub fn products(count: u64) -> String {
    counted(count, "produit")
}

/// `1 article`, `3 articles`.
pub fn articles(count: u64) -> String {
    counted(count, "article")
}

/// Thousandths of `"4.95"`: 4950. `None` if it is not an amount.
pub fn thousandths(amount: &str) -> Option<i64> {
    let (units, decimals) = amount.split_once('.').unwrap_or((amount, ""));
    let decimals = format!("{decimals:0<3}");
    Some(units.parse::<i64>().ok()? * 1000 + decimals.get(..3)?.parse::<i64>().ok()?)
}

/// 4950 becomes `"4.950"`.
pub fn amount(millimes: i64) -> String {
    format!("{}.{:03}", millimes / 1000, millimes % 1000)
}

/// A percentage of an amount in millimes, rounded to the millime as the backend
/// does. `None` if the percentage cannot be read.
pub fn percent_of(millimes: i64, percent: &str) -> Option<i64> {
    // A percentage has two decimals at most: in hundredths of percent.
    let hundredths = thousandths(percent)? / 10;
    Some((millimes * hundredths + 5_000) / 10_000)
}

/// Amount of a line of the cart, computed as the backend does: the discount of
/// the whole line is rounded to the millime.
pub fn line_total(unit_price: &str, promo_percent: Option<&str>, units: i32) -> Option<String> {
    let gross = thousandths(unit_price)? * i64::from(units);
    let discount = match promo_percent {
        Some(percent) => percent_of(gross, percent)?,
        None => 0,
    };
    Some(amount(gross - discount))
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
    fn counts_products() {
        assert_eq!(products(1), "1 produit");
        assert_eq!(products(755), "755 produits");
    }

    #[test]
    fn totals_a_line_to_the_millime() {
        let total = |price, percent, units| line_total(price, percent, units).unwrap();
        assert_eq!(total("37.800", None, 2), "75.600");
        assert_eq!(total("4.955", Some("10.00"), 1), "4.459");
        assert_eq!(total("100", Some("10"), 2), "180.000");
        assert_eq!(line_total("gratuit", None, 1), None);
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
