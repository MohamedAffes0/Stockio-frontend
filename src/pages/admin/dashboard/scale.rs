//! Bars of the chart and graduations of its axis.

use crate::{
    data::{admin::dashboard::DailySales, day::Day},
    format::{month_name, short_month, thousandths},
};

use super::labels;

/// Longer periods are shown month by month.
const MAX_DAILY_BARS: usize = 62;

#[derive(Clone)]
pub struct Bar {
    /// Under the axis.
    pub tick: String,
    /// In the tooltip.
    pub title: String,
    pub orders: i64,
    pub millimes: i64,
    /// Includes today, which is not over.
    pub unfinished: bool,
}

/// One bar a day, or a month for a long period.
pub fn bars(sales: &[DailySales], today: Day) -> (bool, Vec<Bar>) {
    let monthly = sales.len() > MAX_DAILY_BARS;
    let mut bars: Vec<(Day, Bar)> = Vec::new();
    for sale in sales {
        let Some(day) = Day::parse(&sale.day) else {
            continue;
        };
        let key = if monthly { day.first_of_month() } else { day };
        let millimes = thousandths(&sale.sales).unwrap_or(0);
        match bars.last_mut().filter(|(last, _)| *last == key) {
            Some((_, bar)) => {
                bar.orders += sale.orders;
                bar.millimes += millimes;
                bar.unfinished |= day == today;
            }
            None => {
                let (year, month, date) = day.parts();
                let (tick, title) = match monthly {
                    true => (
                        short_month(month).to_owned(),
                        format!("{} {year}", month_name(month)),
                    ),
                    false => (date.to_string(), labels::short_weekday(day)),
                };
                let bar = Bar {
                    tick,
                    title,
                    orders: sale.orders,
                    millimes,
                    unfinished: day == today,
                };
                bars.push((key, bar));
            }
        }
    }
    (monthly, bars.into_iter().map(|(_, bar)| bar).collect())
}

/// Round step of the axis, in millimes, giving four graduations at most.
pub fn step(highest: i64) -> i64 {
    let wanted = (highest.max(1) + 3) / 4;
    let mut power = 1_000;
    loop {
        for factor in [1, 2, 5] {
            if factor * power >= wanted {
                return factor * power;
            }
        }
        power *= 10;
    }
}

/// `40 k` for 40 000 TND.
pub fn graduation(millimes: i64) -> String {
    let dinars = millimes / 1000;
    match dinars {
        0 => "0".to_owned(),
        _ if dinars % 1000 == 0 => format!("{} k", dinars / 1000),
        _ if dinars > 1000 => format!(
            "{} k",
            format!("{}", dinars as f64 / 1000.0).replace('.', ",")
        ),
        _ => dinars.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sale(day: Day, orders: i64) -> DailySales {
        DailySales {
            day: day.iso(),
            orders,
            sales: "10.500".to_owned(),
        }
    }

    #[test]
    fn groups_long_periods_by_month() {
        let first = Day::new(2026, 9, 1);
        let sales: Vec<_> = (0..90).map(|n| sale(first.plus(n), 1)).collect();
        let (monthly, grouped) = bars(&sales, first.plus(89));
        assert!(monthly);
        assert_eq!(grouped.len(), 3);
        assert_eq!(grouped[0].orders, 30);
        assert_eq!(grouped[0].millimes, 315_000);
        assert!(grouped[2].unfinished && !grouped[1].unfinished);

        let (monthly, daily) = bars(&sales[..7], first.plus(89));
        assert!(!monthly);
        assert_eq!((daily.len(), daily[6].tick.as_str()), (7, "7"));
    }

    #[test]
    fn rounds_the_graduations() {
        assert_eq!(step(34_387_699), 10_000_000);
        assert_eq!(step(7_000), 2_000);
        assert_eq!(step(0), 1_000);
        assert_eq!(graduation(40_000_000), "40 k");
        assert_eq!(graduation(2_500_000), "2,5 k");
        assert_eq!(graduation(500_000), "500");
    }
}
