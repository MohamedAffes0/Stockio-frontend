//! How long a stock lasts, as a bar and a number of days.

/// Above, the ML service calls it overstock.
const OVERSTOCK_DAYS: f64 = 180.0;
/// Days filling the whole bar.
const FULL_BAR_DAYS: f64 = 60.0;

#[derive(Debug, PartialEq)]
pub enum Level {
    /// Empty before a new delivery can arrive.
    Short,
    Fine,
    Over,
}

pub struct Coverage {
    pub level: Level,
    /// Share of the bar, in percent.
    pub width: f64,
    pub text: String,
}

/// `cover` is `None` without any demand.
pub fn coverage(stock: i32, cover: Option<f64>, lead_days: i16) -> Coverage {
    let level = match cover {
        _ if stock <= 0 => Level::Short,
        Some(days) if days < f64::from(lead_days) => Level::Short,
        Some(days) if days <= OVERSTOCK_DAYS => Level::Fine,
        _ => Level::Over,
    };
    let days = cover.unwrap_or(f64::INFINITY);
    Coverage {
        level,
        width: (days * 100.0 / FULL_BAR_DAYS).clamp(0.0, 100.0),
        text: cover.map_or_else(
            || "Sans demande".to_owned(),
            // Whole days: a day begun is not covered.
            |days| format!("{} j", days.floor()),
        ),
    }
}

impl Level {
    /// Said with the colour.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Short => "sous le délai fournisseur",
            Self::Fine => "suffisante",
            Self::Over => "surstock",
        }
    }

    pub fn class(&self) -> &'static str {
        match self {
            Self::Short => "cover cover-short",
            Self::Fine => "cover",
            Self::Over => "cover cover-over",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_the_cover_with_the_supplier_delay() {
        let level = |stock, cover, lead| coverage(stock, cover, lead).level;
        assert_eq!(level(60, Some(3.0), 9), Level::Short);
        assert_eq!(level(120, Some(4.0), 3), Level::Fine);
        assert_eq!(level(46, Some(214.0), 12), Level::Over);
        assert_eq!(level(0, Some(0.0), 0), Level::Short);
        assert_eq!(level(5, None, 3), Level::Over);
    }

    #[test]
    fn writes_whole_days_and_fills_the_bar() {
        assert_eq!(coverage(60, Some(3.9), 9).text, "3 j");
        assert_eq!(coverage(60, Some(30.0), 9).width, 50.0);
        assert_eq!(coverage(46, Some(214.0), 12).width, 100.0);
        assert_eq!(coverage(5, None, 3).text, "Sans demande");
    }
}
