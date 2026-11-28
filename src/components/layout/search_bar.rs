use leptos::{ev::SubmitEvent, prelude::*};

use crate::components::ui::icon::Icon;

/// Visual only for now: submitting does nothing.
#[component]
pub fn SearchBar() -> impl IntoView {
    view! {
        <form class="search" role="search" on:submit=|event: SubmitEvent| event.prevent_default()>
            <Icon name="search" />
            <input
                type="search"
                placeholder="Rechercher un produit, une marque…"
                aria-label="Rechercher un produit ou une marque"
            />
            <button type="submit" class="button button-primary">
                "Rechercher"
            </button>
        </form>
    }
}
