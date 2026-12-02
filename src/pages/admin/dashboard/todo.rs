//! What waits right now, whatever the period.

use leptos::prelude::*;

use crate::{data::models::CurrentState, format::order_number};

#[component]
pub fn Todo(state: CurrentState) -> impl IntoView {
    // Number, name, page and whether it is urgent when not zero.
    let entries = [
        (
            state.pending_orders,
            "commandes en attente",
            "/admin/commandes?filtre=en-attente",
            true,
        ),
        (
            state.deliveries_in_progress,
            "livraisons en cours",
            "/admin/livraisons",
            false,
        ),
        (
            state.out_of_stock,
            "produits en rupture",
            "/admin/produits?filtre=rupture",
            true,
        ),
        (
            state.low_stock,
            "stocks bas",
            "/admin/produits?filtre=stock-bas",
            false,
        ),
        (
            state.open_stock_alerts,
            "alertes de stock",
            "/admin/alertes",
            false,
        ),
        (
            state.open_delay_alerts,
            "risques de retard",
            "/admin/alertes",
            true,
        ),
    ];

    view! {
        <section class="todo" aria-labelledby="todo-title">
            <h2 id="todo-title">
                <span class="eyebrow">"À traiter"</span>
                " maintenant"
            </h2>
            <ul>
                {entries
                    .map(|(number, name, href, urgent)| {
                        view! {
                            <li>
                                <a href=href class:urgent={urgent && number > 0}>
                                    <strong>{order_number(number)}</strong>
                                    <span>{name}</span>
                                </a>
                            </li>
                        }
                    })}
            </ul>
        </section>
    }
}
