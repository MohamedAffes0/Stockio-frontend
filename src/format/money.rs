//! Amounts and percentages. They stay text: they are never turned into floats.

/// `"37.8"` becomes `"37,800 TND"`.
pub fn price(amount: &str) -> String {
    let (units, millimes) = amount.split_once('.').unwrap_or((amount, ""));
    format!("{units},{millimes:0<3} TND")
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
}
