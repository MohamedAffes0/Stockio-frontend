//! Giving a confirmed order to a carrier: who can take it, and what is sent.

use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize)]
pub struct Carrier {
    pub user_id: i64,
    pub company_name: String,
    /// `moto`, `voiture`, `camionnette` or `camion`.
    pub vehicle_type: String,
    /// Governorate where the carrier works.
    pub zone: Option<String>,
    /// Deliveries assigned or in transit.
    pub deliveries_in_progress: i64,
}

impl Carrier {
    /// `"Voiture · zone Ariana · 6 livraisons en cours"`
    pub fn summary(&self) -> String {
        let mut vehicle = self.vehicle_type.chars();
        let vehicle: String = vehicle
            .next()
            .map(|first| first.to_uppercase().chain(vehicle).collect())
            .unwrap_or_default();
        let zone = self
            .zone
            .as_deref()
            .map_or("sans zone".to_owned(), |zone| format!("zone {zone}"));
        let load = match self.deliveries_in_progress {
            0 => "aucune livraison en cours".to_owned(),
            1 => "1 livraison en cours".to_owned(),
            count => format!("{count} livraisons en cours"),
        };
        format!("{vehicle} · {zone} · {load}")
    }
}

/// The carriers of the governorate and the others, the least busy first.
pub fn by_zone(mut carriers: Vec<Carrier>, governorate: &str) -> (Vec<Carrier>, Vec<Carrier>) {
    carriers.sort_by_key(|carrier| (carrier.deliveries_in_progress, carrier.user_id));
    carriers
        .into_iter()
        .partition(|carrier| carrier.zone.as_deref() == Some(governorate))
}

/// Body of `POST /deliveries`.
#[derive(Debug, PartialEq, Serialize)]
pub struct Assignment {
    pub order_id: i64,
    pub carrier_id: i64,
    pub promised_at: String,
    pub distance_km: Option<String>,
}

/// Reads the fields as typed. The date is the one of a `datetime-local` input,
/// read as Tunisian time, one hour ahead of UTC all year.
pub fn assignment(
    order_id: i64,
    carrier_id: Option<i64>,
    promised: &str,
    distance: &str,
) -> Result<Assignment, &'static str> {
    let carrier_id = carrier_id.ok_or("Choisissez un livreur.")?;
    let promised = promised
        .get(..16)
        .ok_or("Indiquez la date et l'heure promises.")?;
    let distance = distance.trim().trim_end_matches("km").trim();
    let distance_km = if distance.is_empty() {
        None
    } else {
        let distance = distance.replace(',', ".");
        let (units, decimals) = distance.split_once('.').unwrap_or((&distance, "0"));
        let digits =
            |text: &str| !text.is_empty() && text.chars().all(|digit| digit.is_ascii_digit());
        if !(digits(units) && units.len() <= 6 && digits(decimals) && decimals.len() == 1) {
            return Err("La distance est un nombre de km, avec une décimale au plus.");
        }
        Some(distance)
    };
    Ok(Assignment {
        order_id,
        carrier_id,
        promised_at: format!("{promised}:00+01:00"),
        distance_km,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn carrier(user_id: i64, zone: &str, load: i64) -> Carrier {
        Carrier {
            user_id,
            company_name: "Rapido".to_owned(),
            vehicle_type: "voiture".to_owned(),
            zone: Some(zone.to_owned()),
            deliveries_in_progress: load,
        }
    }

    #[test]
    fn offers_the_least_busy_of_the_zone_first() {
        let all = vec![
            carrier(1, "Ariana", 11),
            carrier(2, "Tunis", 0),
            carrier(3, "Ariana", 6),
        ];
        let (near, others) = by_zone(all, "Ariana");
        let ids = |list: &[Carrier]| list.iter().map(|c| c.user_id).collect::<Vec<_>>();
        assert_eq!((ids(&near), ids(&others)), (vec![3, 1], vec![2]));
        assert_eq!(
            near[0].summary(),
            "Voiture · zone Ariana · 6 livraisons en cours"
        );
    }

    #[test]
    fn reads_the_fields_of_an_assignment() {
        let read = |distance| assignment(7, Some(3), "2026-12-01T18:00", distance);
        let sent = read("11,4 km").unwrap();
        assert_eq!(sent.promised_at, "2026-12-01T18:00:00+01:00");
        assert_eq!(sent.distance_km.as_deref(), Some("11.4"));
        assert_eq!(read("").unwrap().distance_km, None);
        assert_eq!(read("12").unwrap().distance_km.as_deref(), Some("12"));
        for wrong in ["11,45", "-3", "loin", "1."] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
        assert!(assignment(7, None, "2026-12-01T18:00", "").is_err());
        assert!(assignment(7, Some(3), "", "").is_err());
    }
}
