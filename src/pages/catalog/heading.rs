//! Breadcrumb and title. On small screens they are only read aloud.

use leptos::prelude::*;

use super::Filter;
use crate::{components::ui::icon::Icon, format};

#[component]
pub fn Heading(filter: Filter, total: RwSignal<Option<u64>>) -> impl IntoView {
    let title = match (&filter.search, &filter.category) {
        (Some(search), _) => format!("Résultats pour « {search} »"),
        (None, Some(category)) => category.clone(),
        (None, None) => "Tout le catalogue".to_owned(),
    };
    let current = filter
        .category
        .or(filter.search.map(|_| "Recherche".to_owned()));

    view! {
        <header class="catalog-heading">
            <nav class="breadcrumb" aria-label="Fil d'Ariane">
                <a href="/">"Accueil"</a>
                <Icon name="chevron-right" />
                {match current {
                    Some(current) => {
                        view! {
                            <a href="/catalogue">"Catalogue"</a>
                            <Icon name="chevron-right" />
                            <span aria-current="page">{current}</span>
                        }
                            .into_any()
                    }
                    None => view! { <span aria-current="page">"Catalogue"</span> }.into_any(),
                }}
            </nav>
            <h1>{title}</h1>
            <p>
                {move || total.get().map(|total| format!("{} · ", format::products(total)))}
                "prix en TND"
            </p>
        </header>
    }
}
