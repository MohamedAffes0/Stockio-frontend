//! `/admin/produits`: the catalogue with its stocks.

mod row;
mod table;

use leptos::prelude::*;

use self::table::ProductTable;
use super::admin_gate::AdminGate;
use crate::{
    api::{self, Remote},
    components::ui::page_numbers::PageNumbers,
    data::{
        admin_products::{PAGE_SIZE, ProductPage},
        categories::Categories,
    },
};

#[component]
pub fn AdminProductsPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Products />
        </AdminGate>
    }
}

#[component]
fn Products() -> impl IntoView {
    // From 0.
    let page = RwSignal::new(0);
    let list = LocalResource::new(move || api::admin_products::page(page.get()));

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Produits"</h1>
                    <p class="products-summary">{summary}</p>
                </div>
                <a class="button button-primary" href="/admin/produits/nouveau">
                    "Nouveau produit"
                </a>
            </header>
            {results(page, list)}
        </div>
    }
}

/// `12 catégories · prix en TND`, without the count until it is loaded.
fn summary() -> String {
    let categories = Categories::names().len();
    let categories = (categories > 0).then(|| format!("{categories} catégories"));
    [categories, Some("prix en TND".to_owned())]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

fn results(page: RwSignal<i64>, list: Remote<ProductPage>) -> impl IntoView {
    move || match list.get() {
        None => view! { <p class="card-note">"Chargement des produits…"</p> }.into_any(),
        Some(Err(_)) => {
            view! { <p class="card-note" role="alert">"Produits indisponibles."</p> }.into_any()
        }
        Some(Ok(list)) if list.total == 0 => {
            view! { <p class="card card-note">"Aucun produit."</p> }.into_any()
        }
        Some(Ok(list)) => {
            let current = page.get_untracked();
            let count = list.items.len();
            view! {
                <ProductTable items=list.items />
                <PageNumbers
                    current=current
                    size=PAGE_SIZE
                    shown=count
                    total=list.total
                    unit="produits"
                    on_go=move |to| page.set(to)
                />
            }
            .into_any()
        }
    }
}
