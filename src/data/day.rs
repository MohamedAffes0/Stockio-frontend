//! A calendar day, without time, to compute the periods of the dashboard.

use crate::format;

/// Number of days since 1 January 1970.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Day(i64);

impl Day {
    pub fn new(year: i64, month: u32, day: u32) -> Self {
        // Years start in March, so that the leap day is the last one.
        let year = year - i64::from(month <= 2);
        let month = i64::from((month + 9) % 12);
        let leap_days = year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
        Self(365 * year + leap_days + (153 * month + 2) / 5 + i64::from(day) - 1 - 719_468)
    }

    /// The Tunisian day it is, as the backend counts them.
    pub fn today() -> Self {
        let now = String::from(js_sys::Date::new_0().to_iso_string());
        format::tunisian_iso_day(&now)
            .and_then(|day| Self::parse(&day))
            .unwrap_or_else(|| Self::new(1970, 1, 1))
    }

    /// Reads `"2026-11-29"`, the start of a longer date included.
    pub fn parse(text: &str) -> Option<Self> {
        let year = text.get(0..4)?.parse().ok()?;
        let month = text.get(5..7)?.parse().ok()?;
        let day = text.get(8..10)?.parse().ok()?;
        let valid = (1..=12).contains(&month) && (1..=31).contains(&day);
        let read = valid.then(|| Self::new(year, month, day))?;
        // Refuses the days a month does not have.
        (read.parts() == (year, month, day)).then_some(read)
    }

    /// Year, month and day of the month.
    pub fn parts(self) -> (i64, u32, u32) {
        let days = self.0 + 719_468;
        let era = days.div_euclid(146_097);
        let of_era = days.rem_euclid(146_097);
        let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let from_march = (5 * of_year + 2) / 153;
        let day = (of_year - (153 * from_march + 2) / 5 + 1) as u32;
        let month = ((from_march + 2) % 12 + 1) as u32;
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        (year, month, day)
    }

    /// 0 for Monday.
    pub fn weekday(self) -> usize {
        // 1 January 1970 was a Thursday.
        (self.0 + 3).rem_euclid(7) as usize
    }

    pub fn plus(self, days: i64) -> Self {
        Self(self.0 + days)
    }

    /// Days from `earlier` to this one.
    pub fn since(self, earlier: Self) -> i64 {
        self.0 - earlier.0
    }

    pub fn first_of_month(self) -> Self {
        let (year, month, _) = self.parts();
        Self::new(year, month, 1)
    }

    /// `2026-11-29`.
    pub fn iso(self) -> String {
        let (year, month, day) = self.parts();
        format!("{year:04}-{month:02}-{day:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_through_the_calendar_and_back() {
        assert_eq!(Day::new(1970, 1, 1), Day(0));
        for text in ["2026-11-29", "2027-01-01", "2028-02-29", "2000-12-31"] {
            assert_eq!(Day::parse(text).unwrap().iso(), text);
        }
        assert_eq!(Day::parse("2027-02-29"), None);
        assert_eq!(Day::parse("demain"), None);
        let last = Day::new(2026, 12, 31);
        assert_eq!(last.plus(1).iso(), "2027-01-01");
        // A Sunday.
        assert_eq!(Day::new(2026, 11, 29).weekday(), 6);
    }
}
