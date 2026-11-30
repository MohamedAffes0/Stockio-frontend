//! Search, states and category of the list.

use std::time::Duration;

use leptos::prelude::*;

use super::Choices;
use crate::{
    api::Remote,
    components::ui::icon::Icon,
    data::{
        admin::products::{Counts, State},
        categories::Categories,
    },
    format::order_number,
};

/// Pause in the typing before the search is sent.
const TYPING: Duration = Duration::from_millis(300);

#[component]
pub fn Filters(choices: Choices, counts: Remote<Counts>) -> impl IntoView {
    view! {
        <div class="product-filters">
            <Search choices=choices />
            <nav class="product-states" aria-label="État des produits">
                {state_link(choices, counts, None)}
                {State::ALL.map(|state| state_link(choices, counts, Some(state)))}
            </nav>
            <CategorySelect choices=choices />
        </div>
    }
}

fn state_link(choices: Choices, counts: Remote<Counts>, state: Option<State>) -> impl IntoView {
    let href = match state {
        Some(state) => format!("/admin/produits?filtre={}", state.slug()),
        None => "/admin/produits".to_owned(),
    };
    let count = move || {
        let counts = counts.get()?.ok()?;
        let count = state.map_or(counts.all, |state| state.count(&counts));
        Some(order_number(count))
    };

    view! {
        <a href=href aria-current=move || (choices.state.get() == state).then_some("page")>
            {state.map_or("Tous", State::name)}
            " "
            <span>{count}</span>
        </a>
    }
}

#[component]
fn Search(choices: Choices) -> impl IntoView {
    let waiting = StoredValue::new(None::<TimeoutHandle>);
    let cancel = move || {
        if let Some(handle) = waiting.get_value() {
            handle.clear();
        }
    };
    let send = move |text: String| {
        choices.search.set(text);
        choices.go(0);
    };
    let typed = move |event| {
        let text = event_target_value(&event);
        cancel();
        waiting.set_value(set_timeout_with_handle(move || send(text), TYPING).ok());
    };
    on_cleanup(cancel);

    view! {
        <label class="product-search">
            <Icon name="search" />
            <input
                type="search"
                aria-label="Rechercher un produit"
                placeholder="Nom, marque ou référence"
                on:input=typed
            />
        </label>
    }
}

#[component]
fn CategorySelect(choices: Choices) -> impl IntoView {
    let categories = expect_context::<Categories>().0;
    let pick = move |event| {
        choices
            .category
            .set(event_target_value(&event).parse().ok());
        choices.go(0);
    };

    view! {
        <select class="pill-select" aria-label="Catégorie" on:change=pick>
            <option value="">"Catégorie : toutes"</option>
            {move || {
                categories
                    .get()
                    .and_then(Result::ok)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|category| {
                        let id = category.id;
                        view! {
                            <option value=id selected=move || choices.category.get() == Some(id)>
                                {category.name}
                            </option>
                        }
                    })
                    .collect_view()
            }}
        </select>
    }
}
