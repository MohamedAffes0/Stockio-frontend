//! `/commandes`: the client's orders, most recent first.

mod card;
mod filter;
mod footer;

use leptos::prelude::*;

use self::{card::OrderCard, filter::Filter};
use crate::{
    api::{self, ApiError},
    components::ui::{
        button_link::{ButtonLink, ButtonStyle},
        client_only::ClientOnly,
        status_message::StatusMessage,
    },
    data::{
        models::Delivery,
        shop::{order::PlacedOrder, shopper::Shopper},
    },
    format,
};

/// Cards added at a time: each one reads its items and their photos.
const PAGE_SIZE: usize = 10;

#[derive(Clone)]
struct Entry {
    order: PlacedOrder,
    delivery: Option<Delivery>,
}

/// The cards are still useful if the deliveries cannot be read.
async fn load() -> Result<Vec<Entry>, ApiError> {
    let orders = api::shop::orders::all().await?;
    let deliveries = api::shop::orders::deliveries().await.unwrap_or_default();
    Ok(orders
        .into_iter()
        .map(|order| {
            // A client has few deliveries: a search is enough.
            let delivery = deliveries
                .iter()
                .find(|delivery| delivery.order_id == order.id)
                .cloned();
            Entry { order, delivery }
        })
        .collect())
}

#[component]
pub fn OrdersPage() -> impl IntoView {
    view! {
        <ClientOnly refused="Seuls les comptes clients ont des commandes.">
            <Orders />
        </ClientOnly>
    }
}

#[component]
fn Orders() -> impl IntoView {
    let entries = LocalResource::new(load);
    let filter = RwSignal::new(Filter::All);
    let shown = RwSignal::new(PAGE_SIZE);
    let shopper = expect_context::<Shopper>();
    // Restocked products and the coupon may be used again.
    let cancelled = Callback::new(move |_| {
        shopper.cart_changed();
        entries.refetch();
    });

    view! {
        <div class="orders">
            {move || match entries.get() {
                None => view! { <StatusMessage text="Chargement de vos commandes…" /> }.into_any(),
                Some(Err(_)) => {
                    view! {
                        <StatusMessage
                            text="Impossible de charger vos commandes."
                            retry=move |_| entries.refetch()
                        />
                    }
                        .into_any()
                }
                Some(Ok(list)) => {
                    view! { <History list=list filter=filter shown=shown cancelled=cancelled /> }
                        .into_any()
                }
            }}
        </div>
    }
}

#[component]
fn History(
    list: Vec<Entry>,
    filter: RwSignal<Filter>,
    shown: RwSignal<usize>,
    cancelled: Callback<()>,
) -> impl IntoView {
    let count = format::orders(list.len() as u64);
    let ongoing = list
        .iter()
        .filter(|entry| Filter::Ongoing.keeps(&entry.order.status))
        .count();
    let empty = list.is_empty();

    view! {
        <header class="orders-heading">
            <div class="container">
                <h1>"Mes commandes"</h1>
                <p>{count}</p>
            </div>
        </header>
        {if empty {
            view! {
                <div class="container orders-empty">
                    <p>"Vous n'avez pas encore passé de commande."</p>
                    <ButtonLink href="/catalogue" style=ButtonStyle::Primary>
                        "Parcourir le catalogue"
                    </ButtonLink>
                </div>
            }
                .into_any()
        } else {
            view! {
                <filter::Chips selected=filter ongoing=ongoing on_change=move |_| shown.set(PAGE_SIZE) />
                {move || {
                    let selected = filter.get();
                    let mut kept: Vec<Entry> = list
                        .iter()
                        .filter(|entry| selected.keeps(&entry.order.status))
                        .cloned()
                        .collect();
                    let more = kept.len() > shown.get();
                    kept.truncate(shown.get());
                    view! {
                        <div class="container orders-results">
                            {kept
                                .is_empty()
                                .then(|| {
                                    view! { <StatusMessage text="Aucune commande ici." /> }
                                })}
                            <ul class="orders-list">
                                {kept
                                    .into_iter()
                                    .map(|entry| {
                                        view! { <OrderCard entry=entry cancelled=cancelled /> }
                                    })
                                    .collect_view()}
                            </ul>
                            {more
                                .then(|| {
                                    view! {
                                        <button
                                            type="button"
                                            class="button button-outline orders-more"
                                            on:click=move |_| shown.update(|shown| *shown += PAGE_SIZE)
                                        >
                                            "Voir plus de commandes"
                                        </button>
                                    }
                                })}
                        </div>
                    }
                }}
            }
                .into_any()
        }}
    }
}
