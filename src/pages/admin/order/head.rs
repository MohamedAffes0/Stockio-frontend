//! Where the page is, the status of the order and what can be done with it.

use leptos::prelude::*;

use crate::{
    api,
    components::{order::cancel::Cancel, ui::icon::Icon},
    data::{
        admin::{
            deliveries::Tab,
            order_detail::OrderSheet,
            orders::{self, Status},
        },
        saving::Saving,
    },
    format::{self, order_number},
};

/// `Passée aujourd'hui à 14:32 · paiement à la livraison`
fn subtitle(order: &OrderSheet, now: &str) -> String {
    let day = format::day_from(&order.ordered_at, now);
    let placed = match day.zip(format::time(&order.ordered_at)) {
        Some((day, hour)) => format!("Passée {day} à {hour}"),
        None => "Passée".to_owned(),
    };
    match order.payment_method.as_deref() {
        Some("cash_on_delivery") => format!("{placed} · paiement à la livraison"),
        Some(method) => format!("{placed} · paiement : {}", orders::payment_method(method)),
        None => placed,
    }
}

fn refused(status: u16) -> Option<&'static str> {
    (status == 409).then_some("Cette commande a changé entre-temps. Rechargez la page.")
}

#[component]
pub fn Head(
    order: OrderSheet,
    now: String,
    saving: Saving,
    changed: Callback<()>,
) -> impl IntoView {
    let id = order.id;
    let number = order_number(id);
    let (status, class) = match Status::from_value(&order.status) {
        Some(status) => (status.name().to_owned(), status.value()),
        None => (order.status.clone(), ""),
    };
    let confirm = move |_| {
        let task = async move {
            api::admin::orders::confirm(id).await?;
            changed.run(());
            Ok(())
        };
        saving.run(task, "Commande confirmée.", refused);
    };

    // Said by the page: the button leaves with the order it cancelled.
    let cancelled = Callback::new(move |_| {
        saving.notice.set(Some(Ok("Commande annulée.")));
        changed.run(());
    });

    view! {
        <nav class="admin-crumbs" aria-label="Fil d'Ariane">
            <ol>
                <li>
                    <a href="/admin/commandes">"Commandes"</a>
                </li>
                <li aria-current="page">
                    <Icon name="chevron-right" />
                    "n° "
                    {number.clone()}
                </li>
            </ol>
        </nav>
        <header class="admin-page-head">
            <div>
                <div class="admin-order-title">
                    <h1>"Commande n° " {number}</h1>
                    <span class=format!("admin-orders-status {class}")>{status}</span>
                </div>
                <p class="admin-page-summary">{subtitle(&order, &now)}</p>
            </div>
            <div class="admin-order-actions">
                {order
                    .can_cancel()
                    .then(|| {
                        view! {
                            <Cancel
                                order_id=id
                                cancelled=cancelled
                                label="Annuler la commande"
                                class="admin-order-cancel"
                            />
                        }
                    })}
                {order
                    .can_assign()
                    .then(|| {
                        view! {
                            <a class="button button-primary" href=Tab::ToAssign.address(Some(id))>
                                "Affecter un livreur"
                            </a>
                        }
                    })}
                {order
                    .can_confirm()
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                class="button button-primary"
                                disabled=move || saving.sending.get()
                                on:click=confirm
                            >
                                "Confirmer la commande"
                            </button>
                        }
                    })}
            </div>
        </header>
    }
}
