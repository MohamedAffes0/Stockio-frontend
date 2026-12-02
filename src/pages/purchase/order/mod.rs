//! `/commandes/{id}`: following an order, then rating what was received.

mod carrier;
mod delivery_rating;
mod headline;
mod items;
mod product_ratings;
mod rebuy;
mod timeline;

use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_params_map};

use self::{
    carrier::CarrierCard, delivery_rating::DeliveryRating, headline::Headline, items::Items,
    product_ratings::ProductRatings, rebuy::Rebuy, timeline::Timeline,
};
use crate::{
    api,
    components::{
        order::cancel::Cancel,
        ui::{client_only::ClientOnly, icon::Icon, status_message::StatusMessage},
    },
    data::{
        models::Delivery,
        shop::{order::PlacedOrder, shopper::Shopper},
    },
    format,
};

#[component]
pub fn OrderPage() -> impl IntoView {
    view! {
        <ClientOnly refused="Seuls les comptes clients ont des commandes.">
            <Order />
        </ClientOnly>
    }
}

/// The page is still useful if the delivery cannot be read.
async fn load(id: Option<i64>) -> Option<(PlacedOrder, Option<Delivery>)> {
    let id = id?;
    let order = api::shop::orders::find(id).await.ok()?;
    let delivery = api::shop::deliveries::of_order(id).await.ok().flatten();
    Some((order, delivery))
}

#[component]
fn Order() -> impl IntoView {
    let params = use_params_map();
    let id = Memo::new(move |_| {
        params
            .read()
            .get("id")
            .and_then(|id| id.parse::<i64>().ok())
    });
    let found = LocalResource::new(move || load(id.get()));
    let shopper = expect_context::<Shopper>();
    // Restocked products and the coupon may be used again.
    let cancelled = Callback::new(move |_| {
        shopper.cart_changed();
        found.refetch();
    });

    view! {
        {move || match found.get() {
            None => view! { <StatusMessage text="Chargement de la commande…" /> }.into_any(),
            Some(None) => {
                view! {
                    <StatusMessage
                        text="Cette commande est introuvable."
                        retry=move |_| found.refetch()
                    />
                }
                    .into_any()
            }
            Some(Some((order, delivery))) => {
                view! { <Content order=order delivery=delivery cancelled=cancelled /> }.into_any()
            }
        }}
    }
}

#[component]
fn Content(
    order: PlacedOrder,
    delivery: Option<Delivery>,
    cancelled: Callback<()>,
) -> impl IntoView {
    let id = order.id;
    let title = format!("Commande n° {}", format::order_number(id));
    let placed = format!(
        "Passée le {} · {}",
        format::short_date(&order.ordered_at),
        format::price(&order.total)
    );
    let now = String::from(js_sys::Date::new_0().to_iso_string());

    view! {
        <div class="container order-page">
            <header class="order-page-heading">
                <A href="/commandes" attr:class="order-back" attr:aria-label="Mes commandes">
                    <Icon name="chevron-left" />
                </A>
                <h1>{title}</h1>
                <p>{placed}</p>
            </header>
            <Headline order=order.clone() delivery=delivery.clone() now=now.clone() />
            {match order.status.as_str() {
                "delivered" => view! { <Received order=order delivery=delivery /> }.into_any(),
                status => {
                    let open = matches!(status, "pending" | "confirmed");
                    let stopped = matches!(status, "cancelled" | "returned");
                    view! {
                        <div class="order-columns" class:single=stopped>
                            {(!stopped)
                                .then(|| {
                                    view! {
                                        <div class="order-column">
                                            {delivery
                                                .clone()
                                                .map(|delivery| {
                                                    view! { <CarrierCard delivery=delivery /> }
                                                })}
                                            <Timeline order=order.clone() delivery=delivery now=now />
                                        </div>
                                    }
                                })}
                            <div class="order-column">
                                <Items order=order.clone() />
                                {stopped.then(|| view! { <Rebuy items=order.items /> })}
                                {open
                                    .then(|| {
                                        view! {
                                            <Cancel
                                                order_id=id
                                                cancelled=cancelled
                                                label="Annuler la commande"
                                                class="order-page-cancel"
                                            />
                                        }
                                    })}
                                <Problem order_id=id />
                            </div>
                        </div>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

/// A delivered order: the ratings, and buying again.
#[component]
fn Received(order: PlacedOrder, delivery: Option<Delivery>) -> impl IntoView {
    let alone = delivery.is_none();
    let id = order.id;

    view! {
        <div class="order-columns" class:single=alone>
            {delivery
                .map(|delivery| {
                    view! {
                        <div class="order-column">
                            <DeliveryRating delivery=delivery />
                        </div>
                    }
                })}
            <div class="order-column">
                <ProductRatings items=order.items.clone() />
                <Rebuy items=order.items />
                <Problem order_id=id />
            </div>
        </div>
    }
}

#[component]
fn Problem(order_id: i64) -> impl IntoView {
    let help = format!("/aide/contact?commande={order_id}");

    view! {
        <p class="order-problem">
            <Icon name="headphones" />
            <A href=help>"Un problème avec cette commande ?"</A>
        </p>
    }
}
