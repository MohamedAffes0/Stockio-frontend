//! Periods of the dashboard, and the ones they are compared with.

use crate::data::day::Day;

/// The backend refuses longer periods.
pub const MAX_DAYS: i64 = 366;

/// Both days are included.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Period {
    pub from: Day,
    pub to: Day,
}

impl Period {
    pub fn days(self) -> i64 {
        self.to.since(self.from) + 1
    }

    /// As many days, just before.
    fn before(self) -> Self {
        Self {
            from: self.from.plus(-self.days()),
            to: self.from.plus(-1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Week,
    ThirtyDays,
    /// The current month, up to today.
    Month,
    Custom(Period),
}

impl Choice {
    pub fn period(self, today: Day) -> Period {
        let last = |days: i64| Period {
            from: today.plus(1 - days),
            to: today,
        };
        match self {
            Self::Week => last(7),
            Self::ThirtyDays => last(30),
            Self::Month => Period {
                from: today.first_of_month(),
                to: today,
            },
            Self::Custom(period) => period,
        }
    }

    /// The same days of the previous month for a month.
    pub fn previous(self, today: Day) -> Period {
        let period = self.period(today);
        if self != Self::Month {
            return period.before();
        }
        let end_of_previous = period.from.plus(-1);
        let from = end_of_previous.first_of_month();
        let same_day = from.plus(period.days() - 1);
        Period {
            from,
            to: if same_day > end_of_previous {
                end_of_previous
            } else {
                same_day
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(period: Period) -> (String, String) {
        (period.from.iso(), period.to.iso())
    }

    fn pair(from: &str, to: &str) -> (String, String) {
        (from.to_owned(), to.to_owned())
    }

    #[test]
    fn compares_a_week_with_the_one_before() {
        let today = Day::new(2026, 11, 29);
        let week = Choice::Week;
        assert_eq!(
            written(week.period(today)),
            pair("2026-11-23", "2026-11-29")
        );
        assert_eq!(
            written(week.previous(today)),
            pair("2026-11-16", "2026-11-22")
        );
    }

    #[test]
    fn compares_a_month_with_the_same_days_of_the_previous_one() {
        let month = Choice::Month;
        let previous = |today| written(month.previous(today));
        assert_eq!(
            previous(Day::new(2026, 11, 29)),
            pair("2026-10-01", "2026-10-29")
        );
        assert_eq!(
            previous(Day::new(2027, 3, 31)),
            pair("2027-02-01", "2027-02-28")
        );
        assert_eq!(
            previous(Day::new(2027, 1, 5)),
            pair("2026-12-01", "2026-12-05")
        );
    }
}
