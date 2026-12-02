//! Who ordered, where it goes and how it is paid.

use leptos::prelude::*;

use crate::{
    components::ui::icon::Icon,
    data::{
        admin::{
            order_detail::{self, OrderSheet},
            order_history, orders,
        },
        models::Delivery,
    },
};

/// An icon, a value and what it is.
fn fact(icon: &'static str, value: String, note: String) -> impl IntoView {
    view! {
        <p class="admin-order-fact">
            <Icon name=icon />
            <span>
                <strong>{value}</strong>
                <small>{note}</small>
            </span>
        </p>
    }
}

fn carrier(delivery: Option<Delivery>, order_status: &str, now: &str) -> impl IntoView + use<> {
    let (name, note) = match delivery {
        Some(delivery) => {
            let state = match delivery.status.as_str() {
                "assigned" => order_history::promised(Some(&delivery), now),
                "in_transit" => "En route".to_owned(),
                "delivered" => "Livrée".to_owned(),
                _ => "Échec de la livraison".to_owned(),
            };
            let note = [delivery.carrier_phone, Some(state)]
                .into_iter()
                .flatten()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            let name = delivery
                .carrier_company
                .unwrap_or_else(|| "Livreur retiré".to_owned());
            (name, note)
        }
        None if order_status == "pending" => (
            "Aucun livreur · disponible après confirmation".to_owned(),
            String::new(),
        ),
        None => ("Aucun livreur".to_owned(), String::new()),
    };

    view! {
        <div class="admin-order-carrier">
            <Icon name="truck" />
            <p>
                <span>{name}</span>
                <small>{note}</small>
            </p>
        </div>
    }
}

#[component]
pub fn Aside(order: OrderSheet, now: String) -> impl IntoView {
    let payment = order.payment_line(&now);
    let method = match order.payment_method.as_deref() {
        Some("cash_on_delivery") => "À la livraison, en espèces".to_owned(),
        Some(method) => orders::payment_method(method).to_owned(),
        None => "Moyen non renseigné".to_owned(),
    };
    let address = order
        .delivery_address
        .unwrap_or_else(|| "Adresse non renseignée".to_owned());
    let phone = order
        .delivery_phone
        .unwrap_or_else(|| "Téléphone non renseigné".to_owned());

    view! {
        <div class="admin-order-column">
            <section class="admin-order-card" aria-labelledby="order-client-title">
                <h2 id="order-client-title">"Client"</h2>
                {fact("user", order.client_name, order.client_email)}
                <a class="admin-order-more" href=format!("/admin/utilisateurs/{}", order.client_id)>
                    "Voir la fiche client"
                </a>
            </section>
            <section class="admin-order-card" aria-labelledby="order-delivery-title">
                <h2 id="order-delivery-title">"Livraison"</h2>
                {fact("map-pin", address, order_detail::governorate_of(&order.governorate))}
                {fact("headphones", phone, "Téléphone de livraison".to_owned())}
                {carrier(order.delivery, &order.status, &now)}
            </section>
            <section class="admin-order-card" aria-labelledby="order-payment-title">
                <h2 id="order-payment-title">"Paiement"</h2>
                {fact("banknote", method, payment)}
            </section>
        </div>
    }
}
