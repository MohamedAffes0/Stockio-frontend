//! The period chosen on the dashboard, kept in the browser to be found again.

use gloo_storage::{LocalStorage, Storage};

use crate::data::{
    admin::period::{Choice, MAX_DAYS, Period},
    day::Day,
};

const KEY: &str = "stockio.dashboard.period";

/// A preset by its name, a custom period by its two days.
fn write(choice: Choice) -> String {
    match choice {
        Choice::Week => "week".to_owned(),
        Choice::ThirtyDays => "thirty_days".to_owned(),
        Choice::Month => "month".to_owned(),
        Choice::Custom(period) => format!("{} {}", period.from.iso(), period.to.iso()),
    }
}

/// `None` for anything the backend would refuse, as the storage can be edited.
fn read(text: &str) -> Option<Choice> {
    match text {
        "week" => Some(Choice::Week),
        "thirty_days" => Some(Choice::ThirtyDays),
        "month" => Some(Choice::Month),
        _ => {
            let (from, to) = text.split_once(' ')?;
            let period = Period {
                from: Day::parse(from)?,
                to: Day::parse(to)?,
            };
            (1..=MAX_DAYS)
                .contains(&period.days())
                .then_some(Choice::Custom(period))
        }
    }
}

pub fn load() -> Option<Choice> {
    read(&LocalStorage::get::<String>(KEY).ok()?)
}

pub fn save(choice: Choice) {
    // Without storage the choice only lasts while the page is shown.
    if let Err(error) = LocalStorage::set(KEY, write(choice)) {
        leptos::logging::warn!("period not stored: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes() {
        let custom = Choice::Custom(Period {
            from: Day::new(2026, 11, 1),
            to: Day::new(2026, 11, 15),
        });
        for choice in [Choice::Week, Choice::ThirtyDays, Choice::Month, custom] {
            assert_eq!(read(&write(choice)), Some(choice));
        }
    }

    #[test]
    fn ignores_an_unusable_period() {
        for text in ["", "year", "2026-11-15 2026-11-01", "2024-01-01 2026-01-01"] {
            assert_eq!(read(text), None);
        }
    }
}
