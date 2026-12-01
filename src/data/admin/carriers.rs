//! The carriers as an admin lists them, and the form that adds one.

use leptos_router::location::Url;
use serde::{Deserialize, Serialize};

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

/// Body of `POST /users` for a carrier.
#[derive(Debug, PartialEq, Serialize)]
pub struct NewCarrier {
    pub email: String,
    pub password: String,
    pub role: &'static str,
    pub full_name: String,
    pub phone: Option<String>,
    pub carrier: CarrierDetails,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct CarrierDetails {
    pub company_name: String,
    pub vehicle_type: &'static str,
    pub zone: Option<String>,
}

/// What the admin typed in the form; the phone and the zone may stay empty.
pub struct CarrierForm<'a> {
    pub full_name: &'a str,
    pub email: &'a str,
    pub phone: &'a str,
    pub password: &'a str,
    pub company: &'a str,
    pub vehicle: Vehicle,
    pub zone: &'a str,
}

/// The shortest password the backend accepts.
const MIN_PASSWORD: usize = 8;

/// The value without its margins, if anything is left.
fn text(value: &str) -> Option<&str> {
    Some(value.trim()).filter(|value| !value.is_empty())
}

impl CarrierForm<'_> {
    /// Reads the fields as typed, or says which one is wrong.
    pub fn read(&self) -> Result<NewCarrier, &'static str> {
        let full_name = text(self.full_name).ok_or("Indiquez le nom du livreur.")?;
        let email = text(self.email)
            .filter(|email| email.contains('@'))
            .ok_or("Indiquez une adresse e-mail valide.")?;
        let company = text(self.company).ok_or("Indiquez la société du livreur.")?;
        if self.password.chars().count() < MIN_PASSWORD {
            return Err("Le mot de passe doit avoir au moins 8 caractères.");
        }
        Ok(NewCarrier {
            email: email.to_owned(),
            password: self.password.to_owned(),
            role: "carrier",
            full_name: full_name.to_owned(),
            phone: text(self.phone).map(str::to_owned),
            carrier: CarrierDetails {
                company_name: company.to_owned(),
                vehicle_type: self.vehicle.slug(),
                zone: text(self.zone).map(str::to_owned),
            },
        })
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

    fn form() -> CarrierForm<'static> {
        CarrierForm {
            full_name: " Karim Bouzid ",
            email: "karim@sfaxexpress.tn",
            phone: " ",
            password: "motdepasse",
            company: "Sfax Express",
            vehicle: Vehicle::Voiture,
            zone: "Sfax",
        }
    }

    #[test]
    fn reads_the_form_of_a_carrier() {
        let body = form().read().unwrap();
        assert_eq!(body.full_name, "Karim Bouzid");
        assert_eq!(body.phone, None);
        assert_eq!(body.carrier.vehicle_type, "voiture");
        assert_eq!(body.carrier.zone.as_deref(), Some("Sfax"));
        let no_zone = CarrierForm { zone: "", ..form() };
        assert_eq!(no_zone.read().unwrap().carrier.zone, None);
    }

    #[test]
    fn refuses_a_form_with_a_missing_or_short_field() {
        assert!(
            CarrierForm {
                full_name: " ",
                ..form()
            }
            .read()
            .is_err()
        );
        assert!(
            CarrierForm {
                email: "karim",
                ..form()
            }
            .read()
            .is_err()
        );
        assert!(
            CarrierForm {
                company: "",
                ..form()
            }
            .read()
            .is_err()
        );
        assert!(
            CarrierForm {
                password: "court",
                ..form()
            }
            .read()
            .is_err()
        );
    }
}
