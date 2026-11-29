//! `/commandes`: the client's orders, most recent first.

mod card;
mod filter;

use leptos::prelude::*;

use self::{card::OrderCard, filter::Filter};
use crate::{
    api,
    components::ui::{
        button_link::{ButtonLink, ButtonStyle},
        client_only::ClientOnly,
        status_message::StatusMessage,
    },
    data::order::PlacedOrder,
    format,
};

/// Cards added at a time: each one reads its items and their photos.
const PAGE_SIZE: usize = 10;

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
    let entries = LocalResource::new(api::orders::all);
    let filter = RwSignal::new(Filter::All);
    let shown = RwSignal::new(PAGE_SIZE);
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
                    view! { <History list=list filter=filter shown=shown /> }
                        .into_any()
                }
            }}
        </div>
    }
}

#[component]
fn History(
    list: Vec<PlacedOrder>,
    filter: RwSignal<Filter>,
    shown: RwSignal<usize>,
) -> impl IntoView {
    let count = format::orders(list.len() as u64);
    let ongoing = list
        .iter()
        .filter(|order| Filter::Ongoing.keeps(&order.status))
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
                    let mut kept: Vec<PlacedOrder> = list
                        .iter()
                        .filter(|order| selected.keeps(&order.status))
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
                                    .map(|order| view! { <OrderCard order=order /> })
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
