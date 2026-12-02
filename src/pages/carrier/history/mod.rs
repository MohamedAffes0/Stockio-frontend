//! `/livreur/historique`: the deliveries a carrier has finished, by day.

mod card;
mod detail;

use leptos::{ev, prelude::*};

use self::{card::HistoryCard, detail::Detail};
use crate::{
    api,
    components::ui::status_message::StatusMessage,
    data::{
        carrier_history::{Finished, day_title},
        day::Day,
    },
};

/// Cards shown at first, and added by each click.
const PAGE_SIZE: usize = 20;

#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Delivered,
    Failed,
}

impl Filter {
    const ALL: [(Self, &'static str); 3] = [
        (Self::All, "Toutes"),
        (Self::Delivered, "Livrées"),
        (Self::Failed, "Échecs"),
    ];

    fn status(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Delivered => Some("delivered"),
            Self::Failed => Some("failed"),
        }
    }
}

#[component]
pub fn CarrierHistoryPage() -> impl IntoView {
    let filter = RwSignal::new(Filter::All);
    let shown = RwSignal::new(PAGE_SIZE);
    let search = RwSignal::new(String::new());
    let date = RwSignal::new(String::new());
    let picked = RwSignal::new(None::<Finished>);
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" {
            picked.set(None);
        }
    });
    on_cleanup(move || escape.remove());
    let list = LocalResource::new(move || api::user::history::finished(filter.get().status()));

    view! {
        <header class="history-head">
            <div class="container">
                <h1>"Historique"</h1>
            </div>
        </header>
        <div class="history-filters">
            <div class="container" role="group" aria-label="Filtrer les livraisons">
                {Filter::ALL
                    .map(|(choice, label)| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (filter.get() == choice).to_string()
                                on:click=move |_| {
                                    filter.set(choice);
                                    shown.set(PAGE_SIZE);
                                }
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
        <form class="container history-search" role="search" on:submit=|event| event.prevent_default()>
            <label>
                <span class="visually-hidden">"Rechercher une livraison"</span>
                <input
                    type="search"
                    placeholder="N° commande, n° livraison ou client"
                    autocomplete="off"
                    prop:value=move || search.get()
                    on:input=move |event| {
                        search.set(event_target_value(&event));
                        shown.set(PAGE_SIZE);
                    }
                />
            </label>
            <label>
                <span class="visually-hidden">"Date de la livraison"</span>
                <input
                    type="date"
                    prop:value=move || date.get()
                    on:input=move |event| {
                        date.set(event_target_value(&event));
                        shown.set(PAGE_SIZE);
                    }
                />
            </label>
            <button
                type="button"
                class="history-clear"
                hidden=move || search.with(String::is_empty) && date.with(String::is_empty)
                on:click=move |_| {
                    search.set(String::new());
                    date.set(String::new());
                    shown.set(PAGE_SIZE);
                }
            >
                "Effacer"
            </button>
        </form>
        <div class="container history-results">
            {move || match list.get() {
                None => view! { <StatusMessage text="Chargement de l'historique…" /> }.into_any(),
                Some(Err(_)) => {
                    view! {
                        <StatusMessage
                            text="Impossible de charger l'historique."
                            retry=move |_| list.refetch()
                        />
                    }
                        .into_any()
                }
                Some(Ok(items)) => view! { <Days items=items shown=shown picked=picked search=search date=date /> }.into_any(),
            }}
        </div>
        <div class="history-backdrop" on:click=move |_| picked.set(None)></div>
        <aside
            class="card history-detail"
            class:open=move || picked.with(Option::is_some)
            aria-label="Détail de la livraison"
        >
            {move || picked.get().map(|delivery| view! { <Detail picked=picked delivery=delivery /> })}
        </aside>
    }
}

/// The cards under the title of their day; the list is already by date.
#[component]
fn Days(
    items: Vec<Finished>,
    shown: RwSignal<usize>,
    picked: RwSignal<Option<Finished>>,
    search: RwSignal<String>,
    date: RwSignal<String>,
) -> impl IntoView {
    if items.is_empty() {
        return view! { <StatusMessage text="Aucune livraison terminée ici." /> }.into_any();
    }
    let today = Day::today();

    // Read `shown` here, so that the button redraws the list.
    view! {
        {move || {
            let limit = shown.get();
            let (search, date) = (search.get(), date.get());
            let found: Vec<&Finished> = items
                .iter()
                .filter(|item| {
                    item.matches(&search)
                        && (date.is_empty() || item.day().as_deref() == Some(date.as_str()))
                })
                .collect();
            if found.is_empty() {
                return view! { <StatusMessage text="Aucune livraison ne correspond." /> }
                    .into_any();
            }
            let more = found.len() > limit;
            let mut groups: Vec<(String, Vec<Finished>)> = Vec::new();
            for item in found.into_iter().take(limit).cloned() {
                let title = item
                    .day()
                    .map_or_else(|| "Date inconnue".to_owned(), |day| day_title(&day, today));
                match groups.last_mut() {
                    Some((last, cards)) if *last == title => cards.push(item),
                    _ => groups.push((title, vec![item])),
                }
            }
            view! {
                {groups
                    .into_iter()
                    .map(|(title, cards)| {
                        view! {
                            <section class="history-day">
                                <h2>{title}</h2>
                                <ul>
                                    {cards
                                        .into_iter()
                                        .map(|delivery| view! { <HistoryCard delivery=delivery picked=picked /> })
                                        .collect_view()}
                                </ul>
                            </section>
                        }
                    })
                    .collect_view()}
                {more
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                class="button button-outline history-more"
                                on:click=move |_| shown.update(|shown| *shown += PAGE_SIZE)
                            >
                                "Voir plus de livraisons"
                            </button>
                        }
                    })}
            }
                .into_any()
        }}
    }
    .into_any()
}
