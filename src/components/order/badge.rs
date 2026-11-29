//! The state of an order, as a colored label.

use leptos::prelude::*;

/// Label and color of each value of `orders.status`.
fn badge(status: &str) -> (&'static str, &'static str) {
    match status {
        "pending" => ("En attente", "waiting"),
        "confirmed" => ("Confirmée", "moving"),
        "shipped" => ("En route", "moving"),
        "delivered" => ("Livrée", "done"),
        "cancelled" => ("Annulée", "stopped"),
        _ => ("Retournée", "stopped"),
    }
}

#[component]
pub fn OrderBadge(#[prop(into)] status: String) -> impl IntoView {
    let (label, color) = badge(&status);

    view! { <span class=format!("order-badge {color}")>{label}</span> }
}
