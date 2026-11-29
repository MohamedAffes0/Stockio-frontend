//! Bottom of a card: what is expected, and what the client can still do.

use leptos::prelude::*;
use leptos_router::components::A;

use super::Entry;
use crate::{
    components::order::cancel::Cancel,
    format,
    pages::checkout::payment::{CASH, METHODS},
};

fn payment(method: Option<&str>) -> &'static str {
    match method {
        Some(CASH) => "Paiement à la livraison",
        Some(method) => METHODS
            .iter()
            .find(|known| known.value == method)
            .map_or("", |known| known.label),
        None => "",
    }
}

/// `None` if the order has no delivery with a date.
fn expected(entry: &Entry) -> Option<String> {
    let delivery = entry.delivery.as_ref()?;
    if !matches!(delivery.status.as_str(), "assigned" | "in_transit") {
        return None;
    }
    let now = String::from(js_sys::Date::new_0().to_iso_string());
    let deadline = format::deadline(delivery.promised_at.as_deref()?, &now)?;
    Some(format!("Livraison prévue {deadline}"))
}

#[component]
pub fn Footer(entry: Entry, cancelled: Callback<()>) -> impl IntoView {
    let id = entry.order.id;
    let method = payment(entry.order.payment_method.as_deref());

    match entry.order.status.as_str() {
        "pending" | "confirmed" => {
            let text = expected(&entry).unwrap_or_else(|| method.to_owned());
            view! {
                <div class="order-card-footer">
                    <p>{text}</p>
                    <Cancel
                        order_id=id
                        cancelled=cancelled
                        label="Annuler"
                        class="order-cancel"
                    />
                </div>
            }
            .into_any()
        }
        "shipped" => {
            let text = expected(&entry).unwrap_or_else(|| "En cours de livraison".to_owned());
            view! {
                <div class="order-card-footer">
                    <p>{text}</p>
                    <A href=format!("/commande/{id}") attr:class="button button-primary">
                        "Suivre"
                    </A>
                </div>
            }
            .into_any()
        }
        // The rating page does not exist yet: the link says it is coming.
        "delivered" => view! {
            <div class="order-card-footer">
                <p>"Donnez votre avis"</p>
                <A href=format!("/commandes/{id}/avis") attr:class="button button-outline">
                    "Noter"
                </A>
            </div>
        }
        .into_any(),
        status => {
            let text = match (status, entry.order.coupon_code) {
                ("cancelled", Some(_)) => "Annulée · coupon rendu",
                ("cancelled", None) => "Annulée",
                _ => "Retournée",
            };
            view! {
                <div class="order-card-footer">
                    <p>{text}</p>
                </div>
            }
            .into_any()
        }
    }
}
