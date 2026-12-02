//! The delivery activity of a carrier, as `/carriers/{id}` reads and writes it.

use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
pub struct CarrierProfile {
    pub company_name: String,
    /// `moto`, `voiture`, `camionnette` or `camion`.
    pub vehicle_type: String,
    /// Governorate where the carrier works.
    pub zone: Option<String>,
}
