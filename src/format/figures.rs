//! Large amounts, shares and changes of the dashboard.

use super::{money::thousandths, text::order_number};

/// `"606760.595"` becomes `"606 760,595"`; unreadable amounts are kept.
pub fn grouped_amount(amount: &str) -> String {
    match thousandths(amount) {
        Some(millimes) => format!("{},{:03}", order_number(millimes / 1000), millimes % 1000),
        None => amount.to_owned(),
    }
}

fn one_decimal(value: f64) -> String {
    format!("{value:.1} %").replace('.', ",")
}

/// `"89,3 %"`.
pub fn share(part: i64, total: i64) -> String {
    one_decimal(part as f64 * 100.0 / total.max(1) as f64)
}

/// Whether it went up, and by how much. `None` without anything to compare.
pub fn change(now: Option<i64>, before: Option<i64>) -> Option<(bool, String)> {
    let (now, before) = (now?, before.filter(|before| *before > 0)?);
    let percent = (now - before) as f64 * 100.0 / before as f64;
    Some((now >= before, one_decimal(percent.abs())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_the_thousands_of_amounts() {
        assert_eq!(grouped_amount("606760.595"), "606 760,595");
        assert_eq!(grouped_amount("37.8"), "37,800");
    }

    #[test]
    fn writes_shares_and_changes() {
        assert_eq!(share(2871, 3214), "89,3 %");
        assert_eq!(share(0, 0), "0,0 %");
        assert_eq!(
            change(Some(108), Some(100)),
            Some((true, "8,0 %".to_owned()))
        );
        assert_eq!(
            change(Some(98), Some(100)),
            Some((false, "2,0 %".to_owned()))
        );
        assert_eq!(change(Some(5), Some(0)), None);
        assert_eq!(change(None, Some(5)), None);
    }
}
