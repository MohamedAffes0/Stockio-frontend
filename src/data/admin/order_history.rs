//! Where an order stands: what happened, what comes next. The date of the
//! confirmation is not stored.

use super::order_detail::OrderSheet;
use crate::{data::models::Delivery, format};

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Progress {
    Done,
    Current,
    Next,
}

#[derive(Debug)]
pub struct Step {
    pub progress: Progress,
    pub name: &'static str,
    pub detail: String,
}

fn step(progress: Progress, name: &'static str, detail: impl Into<String>) -> Step {
    Step {
        progress,
        name,
        detail: detail.into(),
    }
}

pub fn steps(order: &OrderSheet, now: &str) -> Vec<Step> {
    use Progress::{Current, Done, Next};

    let stamp = |date: Option<&str>| date.and_then(|date| format::stamp(date, now));
    let mut placed = stamp(Some(&order.ordered_at)).unwrap_or_default();
    // The orders of the sample data have no address, and took no stock.
    if order.delivery_address.is_some() {
        placed.push_str(" · stock déduit, panier vidé");
    }
    let mut steps = vec![step(Done, "Commande passée par le client", placed)];
    if order.status == "cancelled" {
        steps.push(step(Done, "Commande annulée", "Elle ne sera pas livrée"));
        return steps;
    }

    let delivery = order.delivery.as_ref();
    let carrier = delivery
        .and_then(|delivery| delivery.carrier_company.clone())
        .unwrap_or_default();
    let left = stamp(delivery.and_then(|delivery| delivery.shipped_at.as_deref()));
    let arrived = stamp(delivery.and_then(|delivery| delivery.delivered_at.as_deref()));
    let assigned = |progress| step(progress, "Livreur affecté", carrier.clone());

    if order.status == "pending" {
        steps.extend([
            step(
                Current,
                "Confirmer la commande",
                "Vérifier le téléphone et l'adresse, puis confirmer",
            ),
            step(Next, "Affecter un livreur", "Après confirmation"),
            step(Next, "Livraison", "Le livreur met à jour l'état"),
        ]);
        return steps;
    }
    steps.push(step(Done, "Commande confirmée", ""));
    match order.status.as_str() {
        "confirmed" if delivery.is_none() => steps.extend([
            step(
                Current,
                "Affecter un livreur",
                "Aucun livreur pour le moment",
            ),
            step(Next, "Livraison", "Le livreur met à jour l'état"),
        ]),
        "confirmed" => steps.extend([
            assigned(Done),
            step(Current, "Livraison", promised(delivery, now)),
        ]),
        "shipped" => steps.extend([
            assigned(Done),
            step(Current, "En route", left.unwrap_or_default()),
        ]),
        status => {
            if delivery.is_some() {
                steps.push(assigned(Done));
            }
            steps.push(match status {
                "returned" => step(Done, "Commande retournée", ""),
                _ => step(Done, "Livrée", arrived.unwrap_or_default()),
            });
        }
    }
    steps
}

/// `"Prévue le 3 décembre avant 18:00"`, empty without a date.
pub fn promised(delivery: Option<&Delivery>, now: &str) -> String {
    delivery
        .and_then(|delivery| delivery.promised_at.as_deref())
        .and_then(|date| format::deadline(date, now))
        .map(|deadline| format!("Prévue {deadline}"))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{super::order_detail::sample, *};

    const NOW: &str = "2026-12-01T15:00:00Z";

    fn names(status: &str) -> Vec<(Progress, &'static str)> {
        steps(&sample(status), NOW)
            .iter()
            .map(|step| (step.progress, step.name))
            .collect()
    }

    #[test]
    fn tells_what_comes_next() {
        use Progress::{Current, Done, Next};

        assert_eq!(
            names("pending"),
            [
                (Done, "Commande passée par le client"),
                (Current, "Confirmer la commande"),
                (Next, "Affecter un livreur"),
                (Next, "Livraison"),
            ]
        );
        assert_eq!(names("confirmed")[2], (Current, "Affecter un livreur"));
        assert_eq!(names("cancelled")[1], (Done, "Commande annulée"));
        assert_eq!(names("delivered").last(), Some(&(Done, "Livrée")));
    }

    #[test]
    fn stamps_the_placing() {
        assert_eq!(
            steps(&sample("pending"), NOW)[0].detail,
            "Aujourd'hui, 14:32 · stock déduit, panier vidé"
        );
    }
}
