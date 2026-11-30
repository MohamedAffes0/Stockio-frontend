//! Days and periods written in French.

use crate::{
    data::{admin::period::Period, day::Day},
    format::{month_name, short_month},
};

const WEEKDAYS: [(&str, &str); 7] = [
    ("Lundi", "Lun."),
    ("Mardi", "Mar."),
    ("Mercredi", "Mer."),
    ("Jeudi", "Jeu."),
    ("Vendredi", "Ven."),
    ("Samedi", "Sam."),
    ("Dimanche", "Dim."),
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
    let (weekday, _) = WEEKDAYS[day.weekday()];
    format!("{weekday} {} {} {year}", number(date), month_name(month))
}

/// `Ven. 27 nov.`
pub fn short_weekday(day: Day) -> String {
    let (_, weekday) = WEEKDAYS[day.weekday()];
    format!("{weekday} {}", short_day(day))
}

/// `27 nov.`
pub fn short_day(day: Day) -> String {
    let (_, month, date) = day.parts();
    format!("{} {}", number(date), short_month(month))
}

/// `1er – 29 novembre`, with both months or years when they differ.
pub fn range(period: Period) -> String {
    let (from_year, from_month, from) = period.from.parts();
    let (to_year, to_month, to) = period.to.parts();
    let end = format!("{} {}", number(to), month_name(to_month));
    if period.from == period.to {
        end
    } else if (from_year, from_month) == (to_year, to_month) {
        format!("{} – {end}", number(from))
    } else if from_year == to_year {
        format!("{} {} – {end}", number(from), month_name(from_month))
    } else {
        let start = format!("{} {} {from_year}", number(from), month_name(from_month));
        format!("{start} – {end} {to_year}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_days_and_periods() {
        let day = Day::new(2026, 11, 29);
        assert_eq!(long_day(day), "Dimanche 29 novembre 2026");
        assert_eq!(short_weekday(Day::new(2026, 11, 27)), "Ven. 27 nov.");
        let range_of = |from, to| range(Period { from, to });
        assert_eq!(range_of(day.first_of_month(), day), "1er – 29 novembre");
        assert_eq!(range_of(day.plus(-29), day), "31 octobre – 29 novembre");
        assert_eq!(
            range_of(Day::new(2025, 12, 30), Day::new(2026, 1, 2)),
            "30 décembre 2025 – 2 janvier 2026"
        );
    }
}
