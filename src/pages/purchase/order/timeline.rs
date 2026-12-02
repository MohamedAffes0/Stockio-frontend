//! The steps of an order that has not arrived yet.

use leptos::prelude::*;

use crate::{
    data::{models::Delivery, shop::order::PlacedOrder},
    format,
};

/// Name of each step and what is known about it.
fn steps(order: &PlacedOrder, delivery: Option<&Delivery>, now: &str) -> [(String, String); 5] {
    let stamp = |date: Option<&str>| date.and_then(|date| format::stamp(date, now));
    let confirmed = match order.status.as_str() {
        "pending" => "En attente de notre équipe",
        _ => "Vérifiée par notre équipe",
    };
    let carrier = delivery.and_then(|delivery| delivery.carrier_company.clone());
    let left = stamp(delivery.and_then(|delivery| delivery.shipped_at.as_deref()));
    let arrival = delivery
        .and_then(|delivery| delivery.promised_at.as_deref())
        .and_then(|date| {
            let (day, hour) = (format::day_from(date, now)?, format::time(date)?);
            Some(match day.as_str() {
                "aujourd'hui" => format!("Avant {hour}"),
                _ => format!("Prévue {day} avant {hour}"),
            })
        });
    let step = |name: &str, detail: String| (name.to_owned(), detail);
    [
        step(
            "Commande passée",
            stamp(Some(&order.ordered_at)).unwrap_or_default(),
        ),
        step("Confirmée", confirmed.to_owned()),
        step(
            "Remise au livreur",
            carrier.unwrap_or_else(|| "Livreur pas encore choisi".to_owned()),
        ),
        (
            format!("En route vers {}", order.governorate),
            left.unwrap_or_default(),
        ),
        step(
            "Livrée",
            arrival.unwrap_or_else(|| "Date pas encore fixée".to_owned()),
        ),
    ]
}

#[component]
pub fn Timeline(order: PlacedOrder, delivery: Option<Delivery>, now: String) -> impl IntoView {
    // Index of the last step done.
    let reached = match order.status.as_str() {
        "confirmed" => 1,
        "shipped" => 3,
        _ => 0,
    };

    view! {
        <ol class="order-box order-timeline">
            {steps(&order, delivery.as_ref(), &now)
                .into_iter()
                .enumerate()
                .map(|(index, (name, detail))| {
                    view! {
                        <li
                            class:done=index <= reached
                            aria-current=(index == reached).then_some("step")
                        >
                            <strong>{name}</strong>
                            <span>{detail}</span>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}
