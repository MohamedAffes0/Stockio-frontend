//! Figures of the curve: its axis, its labels and the end of the stock.

/// Index of the day whose demand empties the stock, `None` if it lasts longer.
pub fn runout(stock: i32, daily: &[f64]) -> Option<usize> {
    if stock <= 0 {
        return (!daily.is_empty()).then_some(0);
    }
    let mut demand = 0.0;
    daily.iter().position(|quantity| {
        demand += quantity;
        demand >= f64::from(stock)
    })
}

/// Round step of the axis, one unit at least, giving four graduations at most.
pub fn step(highest: f64) -> i64 {
    let wanted = highest / 4.0;
    let mut power = 1;
    loop {
        for factor in [1, 2, 5] {
            if (factor * power) as f64 >= wanted {
                return factor * power;
            }
        }
        power *= 10;
    }
}

/// A label a week, and the last day without touching the one before.
pub fn labelled(index: usize, count: usize) -> bool {
    index + 1 == count || (index.is_multiple_of(7) && index + 4 < count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_day_the_stock_runs_out() {
        let daily = [19.0, 19.5, 18.0, 16.0];
        assert_eq!(runout(60, &daily), Some(3));
        assert_eq!(runout(19, &daily), Some(0));
        assert_eq!(runout(0, &daily), Some(0));
        assert_eq!(runout(100, &daily), None);
        assert_eq!(runout(0, &[]), None);
    }

    #[test]
    fn rounds_the_graduations() {
        assert_eq!(step(27.0), 10);
        assert_eq!(step(40.0), 10);
        assert_eq!(step(6.5), 2);
        assert_eq!(step(0.2), 1);
    }

    #[test]
    fn labels_the_weeks_and_the_last_day() {
        let labels = |count| {
            (0..count)
                .filter(|index| labelled(*index, count))
                .collect::<Vec<_>>()
        };
        assert_eq!(labels(28), [0, 7, 14, 21, 27]);
        assert_eq!(labels(23), [0, 7, 14, 22]);
    }
}
