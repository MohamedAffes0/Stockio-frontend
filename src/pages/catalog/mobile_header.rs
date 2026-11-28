//! Title, cart and search of small screens, in place of the site header.

use leptos::prelude::*;

use crate::components::{layout::search_bar::SearchBar, ui::icon::Icon};

#[component]
pub fn MobileHeader(total: Signal<Option<u64>>) -> impl IntoView {
    let placeholder = Signal::derive(move || match total.get() {
        Some(total) => format!("Rechercher parmi {total} produits"),
        None => "Rechercher un produit".to_owned(),
    });

    view! {
        <div class="catalog-mobile-header">
            <div class="container">
                <p class="catalog-mobile-title" aria-hidden="true">
                    "Catalogue"
                </p>
                <a href="/panier" aria-label="Panier">
                    <Icon name="shopping-bag" />
                </a>
                <SearchBar placeholder=placeholder />
            </div>
        </div>
    }
}
