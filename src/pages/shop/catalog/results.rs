//! The grid and the button that extends it.

use leptos::prelude::*;

use super::listing::Listing;
use crate::{
    components::{
        product::product_card::ProductCard,
        ui::{load_more::LoadMore, status_message::StatusMessage},
    },
    format,
};

#[component]
pub fn Results(
    listing: Listing,
    category_id: Option<i32>,
    search: Option<String>,
) -> impl IntoView {
    let search = StoredValue::new(search);
    let load = move || listing.load_more(category_id, search.get_value());
    // The categories may be read again: the first page is only asked for once.
    if listing.total.get_untracked().is_none() {
        load();
    }

    let shown = move || listing.items.with(Vec::len) as u64;
    let total = move || listing.total.get().unwrap_or_default();

    view! {
        <section class="catalog-results" aria-label="Produits">
            {move || {
                listing
                    .total
                    .get()
                    .map(|total| view! { <p class="catalog-count">{format::products(total)}</p> })
            }}
            <ul class="listing-grid">
                <For
                    each=move || listing.items.get()
                    key=|product| product.id
                    children=|product| view! { <li><ProductCard product=product /></li> }
                />
            </ul>
            {move || {
                if listing.failed.get() {
                    view! {
                        <StatusMessage
                            text="Impossible de charger les produits."
                            retry=move |_| load()
                        />
                    }
                        .into_any()
                } else if listing.total.get().is_none() {
                    view! { <StatusMessage text="Chargement des produits…" /> }.into_any()
                } else if total() == 0 {
                    view! { <StatusMessage text="Aucun produit ne correspond." /> }.into_any()
                } else {
                    view! {
                        <LoadMore
                            shown=Signal::derive(shown)
                            total=Signal::derive(total)
                            loading=listing.loading
                            on_more=move |_| load()
                        />
                    }
                        .into_any()
                }
            }}
        </section>
    }
}
