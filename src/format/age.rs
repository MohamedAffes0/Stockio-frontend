//! How long ago something happened.

use super::moment::tunisian;

/// `"il y a 35 min"`, `"il y a 2 h"` or `"il y a 3 j"`, seen at `now`.
pub fn age(date: &str, now: &str) -> Option<String> {
    let minutes = |date| {
        let at = tunisian(date)?;
        Some(at.day_number() * 1440 + i64::from(at.hour * 60 + at.minute))
    };
    let passed = (minutes(now)? - minutes(date)?).max(0);
    Some(match passed {
        0 => "à l'instant".to_owned(),
        1..60 => format!("il y a {passed} min"),
        60..1440 => format!("il y a {} h", passed / 60),
        _ => format!("il y a {} j", passed / 1440),
    })
}

/// Time from `date` to `now`: `"45 min"`, `"1 h 20"` or `"3 j 2 h"`.
pub fn late_by(date: &str, now: &str) -> Option<String> {
    let minutes = |date| {
        let at = tunisian(date)?;
        Some(at.day_number() * 1440 + i64::from(at.hour * 60 + at.minute))
    };
    let passed = (minutes(now)? - minutes(date)?).max(0);
    Some(match (passed / 1440, passed / 60 % 24, passed % 60) {
        (0, 0, minutes) => format!("{minutes} min"),
        (0, hours, 0) => format!("{hours} h"),
        (0, hours, minutes) => format!("{hours} h {minutes:02}"),
        (days, 0, _) => format!("{days} j"),
        (days, hours, _) => format!("{days} j {hours} h"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_how_long_ago() {
        let now = "2026-11-30T12:00:00Z";
        let ago = |date| age(date, now).unwrap();
        assert_eq!(ago("2026-11-30T12:00:00Z"), "à l'instant");
        assert_eq!(ago("2026-11-30T11:25:00Z"), "il y a 35 min");
        assert_eq!(ago("2026-11-30T09:59:00Z"), "il y a 2 h");
        assert_eq!(ago("2026-11-27T11:00:00Z"), "il y a 3 j");
        assert_eq!(age("bientôt", now), None);
        assert_eq!(late_by("2026-11-30T10:40:00Z", now).unwrap(), "1 h 20");
        assert_eq!(late_by("2026-11-30T11:15:00Z", now).unwrap(), "45 min");
        assert_eq!(late_by("2026-11-28T09:30:00Z", now).unwrap(), "2 j 2 h");
    }
}
