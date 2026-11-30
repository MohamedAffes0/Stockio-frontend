use leptos::{ev::SubmitEvent, prelude::*};
use leptos_router::hooks::{use_navigate, use_query_map};

use crate::{components::ui::icon::Icon, data::shop::links};

/// Searches the catalogue; an empty search shows all of it.
#[component]
pub fn SearchBar(#[prop(optional, into)] placeholder: Option<Signal<String>>) -> impl IntoView {
    let query = use_query_map();
    let navigate = use_navigate();
    // Follows the address, so that the field shows what is searched.
    let text = RwSignal::new(String::new());
    Effect::new(move |_| text.set(query.read().get("q").unwrap_or_default()));

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let searched = text.get_untracked();
        let href = match searched.trim() {
            "" => "/catalogue".to_owned(),
            searched => links::search(searched),
        };
        navigate(&href, Default::default());
    };
    let placeholder = move || {
        placeholder.map_or_else(
            || "Rechercher un produit, une marque…".to_owned(),
            |placeholder| placeholder.get(),
        )
    };

    view! {
        <form class="search" role="search" on:submit=submit>
            <Icon name="search" />
            <input
                type="search"
                placeholder=placeholder
                aria-label="Rechercher un produit ou une marque"
                bind:value=text
            />
            <button type="submit" class="button button-primary">
                "Rechercher"
            </button>
        </form>
    }
}
