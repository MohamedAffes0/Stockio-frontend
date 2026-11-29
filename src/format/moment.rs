//! Reading the UTC dates of the backend as Tunisian ones.

pub(super) const MONTHS: [&str; 12] = [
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

/// A moment in Tunisian time.
pub(super) struct Moment {
    pub(super) year: u32,
    pub(super) month: u32,
    pub(super) day: u32,
    pub(super) hour: u32,
    pub(super) minute: u32,
}

/// Reads a UTC date; Tunisia is one hour ahead all year.
pub(super) fn tunisian(date: &str) -> Option<Moment> {
    let number = |range: std::ops::Range<usize>| date.get(range)?.parse::<u32>().ok();
    let (mut year, mut month, mut day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (mut hour, minute) = (number(11..13)? + 1, number(14..16)?);
    if !(1..=12).contains(&month) {
        return None;
    }
    if hour == 24 {
        hour = 0;
        day += 1;
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let length = match month {
            2 => 28 + u32::from(leap),
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if day > length {
            day = 1;
            month = month % 12 + 1;
            year += u32::from(month == 1);
        }
    }
    Some(Moment {
        year,
        month,
        day,
        hour,
        minute,
    })
}

pub fn month_name(month: u32) -> &'static str {
    MONTHS[month as usize - 1]
}

/// `nov.`, or the whole name of a short month.
pub fn short_month_name(month: u32) -> &'static str {
    match month {
        1 => "janv.",
        2 => "févr.",
        4 => "avr.",
        7 => "juil.",
        9 => "sept.",
        10 => "oct.",
        11 => "nov.",
        12 => "déc.",
        other => month_name(other),
    }
}

impl Moment {
    /// Days since a fixed date, to count those between two moments.
    pub(super) fn day_number(&self) -> i64 {
        // Years start in March, so that the leap day is the last one.
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let month = i64::from((self.month + 9) % 12);
        let leap_days = year / 4 - year / 100 + year / 400;
        365 * year + leap_days + (153 * month + 2) / 5 + i64::from(self.day)
    }

    /// `18:00`.
    pub(super) fn clock(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    pub(super) fn same_day(&self, other: &Self) -> bool {
        (self.year, self.month, self.day) == (other.year, other.month, other.day)
    }

    /// `4 novembre`.
    pub(super) fn day_name(&self) -> String {
        format!("{} {}", self.day, month_name(self.month))
    }

    pub(super) fn short_month(&self) -> &'static str {
        short_month_name(self.month)
    }
}
