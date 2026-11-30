use leptos::prelude::*;

use crate::{
    api,
    components::ui::{icon::Icon, status_message::StatusMessage},
    data::models::{Delivery, Order},
    format,
};

/// Values of `orders.status` for an order still on its way, with their labels.
const STEPS: [(&str, &str); 4] = [
    ("pending", "Reçue"),
    ("confirmed", "Confirmée"),
    ("shipped", "En route"),
    ("delivered", "Livrée"),
];

/// Nothing is shown without a delivery.
#[component]
pub fn CurrentDelivery() -> impl IntoView {
    let delivery = LocalResource::new(api::shop::account::current_delivery);

    view! {
        {move || match delivery.get() {
            Some(Ok(Some((planned, order)))) => {
                view! { <DeliveryCard delivery=planned order=order /> }.into_any()
            }
            Some(Err(_)) => {
                view! {
                    <StatusMessage
                        text="Impossible de charger votre livraison."
                        retry=move |_| delivery.refetch()
                    />
                }
                    .into_any()
            }
            _ => ().into_any(),
        }}
    }
}

#[component]
fn DeliveryCard(delivery: Delivery, order: Order) -> impl IntoView {
    let title = format!("Commande en cours n° {}", order.id);
    let follow = format!("/commandes/{}", order.id);
    let reached = STEPS.iter().position(|(status, _)| *status == order.status);
    let promised = delivery
        .promised_at
        .map(|date| format!(" · prévue le {}", format::day_month(&date)));

    view! {
        <section class="container order-tracking" aria-labelledby="order-title">
            <div class="order-summary">
                <Icon name="package" />
                <div>
                    <h2 id="order-title">{title}</h2>
                    <p>{format::price(&order.total)} {promised}</p>
                </div>
            </div>
            <ol class="order-steps">
                {STEPS
                    .iter()
                    .enumerate()
                    .map(|(step, (_, label))| {
                        let current = (Some(step) == reached).then_some("step");
                        view! {
                            <li class:done=Some(step) <= reached aria-current=current>
                                {*label}
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
            <a class="more-link" href=follow>
                "Suivre"
                <Icon name="arrow-right" />
            </a>
        </section>
    }
}
