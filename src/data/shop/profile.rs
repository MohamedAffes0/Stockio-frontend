//! The optional profile of a client, as `/clients/me` reads and writes it.

use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
pub struct ClientProfile {
    /// `YYYY-MM-DD`.
    pub birth_date: Option<String>,
    pub sex: Option<String>,
    pub governorate: Option<String>,
    pub city: Option<String>,
    pub occupation: Option<String>,
    pub education_level: Option<String>,
    pub marital_status: Option<String>,
    pub household_size: Option<i16>,
    pub income_bracket: Option<String>,
    /// The profile is only used for suggestions if `true`.
    pub consent_profiling: bool,
    /// Ids of categories.
    pub interests: Vec<i32>,
}
