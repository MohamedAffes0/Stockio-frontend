//! Days and periods written in French.

use crate::{
    data::day::Day,
    format::{month_name, short_month},
};

const WEEKDAYS: [&str; 7] = [
    "Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche",
];

fn number(day: u32) -> String {
    match day {
        1 => "1er".to_owned(),
        other => other.to_string(),
    }
}

/// `Dimanche 29 novembre 2026`.
pub fn long_day(day: Day) -> String {
    let (year, month, date) = day.parts();
    let weekday = WEEKDAYS[day.weekday()];
    format!("{weekday} {} {} {year}", number(date), month_name(month))
}

/// `27 nov.`
pub fn short_day(day: Day) -> String {
    let (_, month, date) = day.parts();
    format!("{} {}", number(date), short_month(month))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_days_and_periods() {
        let day = Day::new(2026, 11, 29);
        assert_eq!(long_day(day), "Dimanche 29 novembre 2026");
    }
}
