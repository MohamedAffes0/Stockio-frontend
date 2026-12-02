//! French names and figures of the alerts.

use crate::{data::admin::alert::Alert, format::order_number};

pub fn severity(severity: &str) -> &'static str {
    match severity {
        "critical" => "Critique",
        "warning" => "Attention",
        _ => "Info",
    }
}

/// Short name of a type, and the model raising it.
pub fn kind(alert_type: &str) -> (&'static str, &'static str) {
    match alert_type {
        "stockout_risk" => ("Rupture", "M3"),
        "overstock" => ("Surstock", "M3"),
        "delivery_delay_risk" => ("Retard", "M4"),
        _ => ("Alerte", "IA"),
    }
}

/// What the alert is about.
pub fn subject(alert: &Alert) -> String {
    match &alert.entity_name {
        Some(name) => name.clone(),
        None if alert.delivery.is_some() => {
            format!("Livraison n° {}", order_number(alert.entity_id))
        }
        None => format!("Élément supprimé n° {}", alert.entity_id),
    }
}

/// Reference of the product, or destination and carrier of the delivery.
pub fn details(alert: &Alert) -> Option<String> {
    if let Some(product) = &alert.product {
        return Some(product.sku.clone());
    }
    let delivery = alert.delivery.as_ref()?;
    let parts: Vec<_> = [&delivery.governorate, &delivery.carrier_name]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

pub fn delivery_status(status: &str) -> &'static str {
    match status {
        "assigned" => "Affectée",
        "in_transit" => "En route",
        "delivered" => "Livrée",
        "failed" => "Échouée",
        _ => "Inconnu",
    }
}

/// `20`, `9,4` or `0,12`: no more decimals than needed to be read.
pub fn quantity(value: f64) -> String {
    let decimals = if value < 1.0 { 2 } else { 1 };
    let text = format!("{value:.decimals$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        &text
    };
    text.replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_quantities_with_the_useful_decimals() {
        assert_eq!(quantity(20.0), "20");
        assert_eq!(quantity(9.44), "9,4");
        assert_eq!(quantity(0.123), "0,12");
        assert_eq!(quantity(0.0), "0");
    }
}
