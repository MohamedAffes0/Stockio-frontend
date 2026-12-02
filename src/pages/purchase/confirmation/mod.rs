//! `/commande/{id}`: an order that was just placed, or one being followed.

mod timeline;

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use self::timeline::Timeline;
use crate::{
    api,
    components::{
        order::cancel::Cancel,
        ui::{
            button_link::{ButtonLink, ButtonStyle},
            client_only::ClientOnly,
            icon::Icon,
            status_message::StatusMessage,
        },
    },
    data::{
        session::Session,
        shop::{order::PlacedOrder, shopper::Shopper},
    },
    format,
    pages::purchase::checkout::payment::{CASH, METHODS},
};

const NOT_FOUND: &str = "Cette commande est introuvable.";

#[component]
pub fn ConfirmationPage() -> impl IntoView {
    view! {
        <ClientOnly refused="Seuls les comptes clients ont des commandes.">
            <Confirmation />
        </ClientOnly>
    }
}

#[component]
fn Confirmation() -> impl IntoView {
    let params = use_params_map();
    let id = Memo::new(move |_| {
        params
            .read()
            .get("id")
            .and_then(|id| id.parse::<i64>().ok())
    });
    let order = LocalResource::new(move || {
        let id = id.get();
        async move {
            match id {
                Some(id) => api::shop::orders::find(id).await.ok(),
                None => None,
            }
        }
    });
    let shopper = expect_context::<Shopper>();
    // Restocked products and the coupon may be used again.
    let cancelled = Callback::new(move |_| {
        shopper.cart_changed();
        order.refetch();
    });

    view! {
        {move || match order.get() {
            None => view! { <StatusMessage text="Chargement de la commande…" /> }.into_any(),
            Some(None) => {
                view! { <StatusMessage text=NOT_FOUND retry=move |_| order.refetch() /> }.into_any()
            }
            Some(Some(order)) => view! { <Placed order=order cancelled=cancelled /> }.into_any(),
        }}
    }
}

#[component]
fn Placed(order: PlacedOrder, cancelled: Callback<()>) -> impl IntoView {
    let session = expect_context::<Session>();
    let first_name = session
        .user
        .get_untracked()
        .and_then(|user| user.full_name.split_whitespace().next().map(str::to_owned))
        .unwrap_or_default();
    let number = format::order_number(order.id);
    let open = matches!(order.status.as_str(), "pending" | "confirmed");
    let stopped = match order.status.as_str() {
        "cancelled" => Some("annulée"),
        "returned" => Some("retournée"),
        _ => None,
    };
    let title = match (stopped, order.status.as_str()) {
        (Some(state), _) => format!("Commande {state}"),
        (None, "shipped" | "delivered") => format!("Commande n° {number}"),
        (None, _) => format!("Merci, {first_name} !"),
    };
    let message = match (stopped, order.status.as_str()) {
        (Some(state), _) => format!("Votre commande n° {number} a été {state}."),
        (None, "pending") => {
            let phone = order.delivery_phone.clone().unwrap_or_default();
            format!(
                "Votre commande n° {number} est enregistrée. Nous vous appelons au {phone} pour la confirmer."
            )
        }
        (None, "shipped") => "Votre commande est en route.".to_owned(),
        (None, "delivered") => "Votre commande a été livrée.".to_owned(),
        (None, _) => format!("Votre commande n° {number} est enregistrée."),
    };
    let order_id = order.id;

    view! {
        <div class="container confirmation">
            <span class="confirmation-mark" class:stopped=stopped.is_some()>
                <Icon name="check" />
            </span>
            <h1>{title}</h1>
            <p class="confirmation-message">{message}</p>
            {stopped.is_none().then(|| view! { <Timeline order=order.clone() /> })}
            <Details order=order />
            <ButtonLink href=format!("/commandes/{order_id}") style=ButtonStyle::Primary>
                "Suivre ma commande"
                <Icon name="arrow-right" />
            </ButtonLink>
            <ButtonLink href="/catalogue" style=ButtonStyle::Outline>
                "Continuer mes achats"
            </ButtonLink>
            {open
                .then(|| {
                    view! {
                        <Cancel
                            order_id=order_id
                            cancelled=cancelled
                            label="Annuler la commande"
                            class="confirmation-cancel"
                        />
                    }
                })}
        </div>
    }
}

/// Where it goes and how it is paid.
#[component]
fn Details(order: PlacedOrder) -> impl IntoView {
    let total = format::price(&order.total);
    let method = order.payment_method.unwrap_or_default();
    let (icon, amount, detail) = if method == CASH {
        (
            "banknote",
            format!("{total} à régler à la livraison"),
            "En espèces, au livreur".to_owned(),
        )
    } else {
        let found = METHODS.iter().find(|known| known.value == method);
        (
            found.map_or("banknote", |known| known.icon),
            format!("{total} à régler"),
            found.map_or_else(String::new, |known| known.label.to_owned()),
        )
    };

    view! {
        <p class="confirmation-card confirmation-detail">
            <Icon name="map-pin" />
            <span>
                <strong>{order.governorate}</strong>
                <small>{order.delivery_address}</small>
            </span>
        </p>
        <p class="confirmation-card confirmation-detail">
            <Icon name=icon />
            <span>
                <strong>{amount}</strong>
                <small>{detail}</small>
            </span>
        </p>
    }
}
