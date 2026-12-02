//! The steps of an order, up to the one reached.

use leptos::prelude::*;

use crate::{data::shop::order::PlacedOrder, format};

/// Status, name and what happens then.
const STEPS: [(&str, &str, &str); 4] = [
    ("pending", "En attente de confirmation", ""),
    (
        "confirmed",
        "Confirmée",
        "Préparation à l'entrepôt de Tunis",
    ),
    ("shipped", "Expédiée", "Remise au livreur"),
    (
        "delivered",
        "Livrée",
        "Date fixée à l'affectation du livreur",
    ),
];

#[component]
pub fn Timeline(order: PlacedOrder) -> impl IntoView {
    let reached = STEPS
        .iter()
        .position(|(status, ..)| *status == order.status)
        .unwrap_or(0);
    let ordered = format::tunisian_date_time(&order.ordered_at);

    view! {
        <ol class="timeline confirmation-card">
            {STEPS
                .iter()
                .enumerate()
                .map(|(index, (_, name, detail))| {
                    let detail = match index {
                        0 => ordered.clone(),
                        _ => (*detail).to_owned(),
                    };
                    view! {
                        <li
                            class:done=index <= reached
                            aria-current=(index == reached).then_some("step")
                        >
                            <strong>{*name}</strong>
                            <span>{detail}</span>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}
