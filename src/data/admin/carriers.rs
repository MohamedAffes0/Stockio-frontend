//! The carriers as an admin lists them.

use leptos_router::location::Url;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct CarrierRow {
    pub full_name: String,
    pub email: String,
    pub company_name: String,
    /// `moto`, `voiture`, `camionnette` or `camion`.
    pub vehicle_type: String,
    /// Governorate where the carrier works.
    pub zone: Option<String>,
    /// Deliveries assigned or in transit.
    pub deliveries_in_progress: i64,
}

/// Number beside each tab.
#[derive(Clone, Deserialize)]
pub struct CarrierCounts {
    pub all: i64,
    pub moto: i64,
    pub voiture: i64,
    pub camionnette: i64,
    pub camion: i64,
}

impl CarrierCounts {
    /// `"40 livreurs"`, `"1 livreur"`.
    pub fn summary(&self) -> String {
        match self.all {
            1 => "1 livreur".to_owned(),
            count => format!("{count} livreurs"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Vehicle {
    Voiture,
    Moto,
    Camionnette,
    Camion,
}

impl Vehicle {
    pub const ALL: [Self; 4] = [Self::Voiture, Self::Moto, Self::Camionnette, Self::Camion];

    /// Value of `?vehicule=` in the address of the page.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Voiture => "voiture",
            Self::Moto => "moto",
            Self::Camionnette => "camionnette",
            Self::Camion => "camion",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|vehicle| vehicle.slug() == slug)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Voiture => "Voiture",
            Self::Moto => "Moto",
            Self::Camionnette => "Camionnette",
            Self::Camion => "Camion",
        }
    }

    /// How a row names its vehicle, which the backend sends in lower case.
    pub fn name_of(vehicle_type: &str) -> String {
        Self::from_slug(vehicle_type)
            .map_or_else(|| vehicle_type.to_owned(), |v| v.name().to_owned())
    }

    pub fn count(self, counts: &CarrierCounts) -> i64 {
        match self {
            Self::Voiture => counts.voiture,
            Self::Moto => counts.moto,
            Self::Camionnette => counts.camionnette,
            Self::Camion => counts.camion,
        }
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct Filter {
    pub vehicle: Option<Vehicle>,
    pub zone: Option<String>,
    pub search: String,
}

impl Filter {
    /// Query string of `GET /carriers`.
    pub fn query(&self) -> String {
        let mut query = Vec::new();
        if let Some(vehicle) = self.vehicle {
            query.push(format!("vehicle_type={}", vehicle.slug()));
        }
        if let Some(zone) = &self.zone {
            query.push(format!("zone={}", Url::escape(zone)));
        }
        let search = self.search.trim();
        if !search.is_empty() {
            query.push(format!("q={}", Url::escape(search)));
        }
        query.join("&")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_query_of_a_search() {
        assert_eq!(Filter::default().query(), "");
        // Escaping the typed text needs the browser.
        let filter = Filter {
            vehicle: Some(Vehicle::Moto),
            zone: None,
            search: "  ".to_owned(),
        };
        assert_eq!(filter.query(), "vehicle_type=moto");
    }

    #[test]
    fn reads_the_vehicle_of_the_address() {
        for vehicle in Vehicle::ALL {
            assert_eq!(Vehicle::from_slug(vehicle.slug()), Some(vehicle));
        }
        assert_eq!(Vehicle::from_slug("autre"), None);
        assert_eq!(Vehicle::name_of("moto"), "Moto");
    }

    #[test]
    fn counts_the_carriers_in_words() {
        let counts = |all| CarrierCounts {
            all,
            moto: 0,
            voiture: 0,
            camionnette: 0,
            camion: 0,
        };
        assert_eq!(counts(1).summary(), "1 livreur");
        assert_eq!(counts(40).summary(), "40 livreurs");
    }
}
