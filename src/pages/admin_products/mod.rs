//! `/admin/produits`: the catalogue with its stocks.

mod filters;
mod row;
mod table;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use self::{filters::Filters, table::ProductTable};
use super::admin_gate::AdminGate;
use crate::{
    api::{self, Remote},
    components::ui::page_numbers::PageNumbers,
    data::{
        admin::products::{Counts, Filter, PAGE_SIZE, ProductPage, State},
        categories::Categories,
    },
    format::order_number,
};

#[component]
pub fn AdminProductsPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Products />
        </AdminGate>
    }
}

/// What the admin typed and chose; the state comes from the address.
#[derive(Clone, Copy)]
struct Choices {
    state: Memo<Option<State>>,
    category: RwSignal<Option<i32>>,
    search: RwSignal<String>,
    /// The page, and the state it was chosen in: another state starts over.
    page: RwSignal<(Option<State>, i64)>,
}

impl Choices {
    fn new() -> Self {
        // `?filtre=rupture`, as the dashboard links to it.
        let query = use_query_map();
        let state = Memo::new(move |_| {
            query.with(|query| query.get("filtre").and_then(|slug| State::from_slug(&slug)))
        });
        let page = RwSignal::new((None, 0));
        // Forgets the page left, so that coming back to a state starts over too.
        Effect::watch(
            move || state.get(),
            move |state, _, _| page.set((*state, 0)),
            false,
        );
        Self {
            state,
            category: RwSignal::new(None),
            search: RwSignal::new(String::new()),
            page,
        }
    }

    fn filter(self) -> Filter {
        let state = self.state.get();
        let (of, page) = self.page.get();
        Filter {
            state,
            category: self.category.get(),
            search: self.search.get(),
            page: if of == state { page } else { 0 },
        }
    }

    fn go(self, page: i64) {
        self.page.set((self.state.get_untracked(), page));
    }
}

#[component]
fn Products() -> impl IntoView {
    let choices = Choices::new();
    let filter = Memo::new(move |_| choices.filter());
    let list = LocalResource::new(move || api::admin::products::page(filter.get()));
    let counts = LocalResource::new(api::admin::products::counts);

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Produits"</h1>
                    <p class="admin-page-summary">{move || summary(counts)}</p>
                </div>
                <a class="button button-primary" href="/admin/produits/nouveau">
                    "Nouveau produit"
                </a>
            </header>
            <Filters choices=choices counts=counts />
            {results(choices, filter, list)}
        </div>
    }
}

/// `755 produits actifs · 12 catégories · prix en TND`, without the parts not
/// loaded yet.
fn summary(counts: Remote<Counts>) -> String {
    let active = counts.get().and_then(Result::ok).map(|counts| {
        let active = counts.all - counts.inactive;
        format!("{} produits actifs", order_number(active))
    });
    let categories = Categories::names().len();
    let categories = (categories > 0).then(|| format!("{categories} catégories"));
    [active, categories, Some("prix en TND".to_owned())]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

fn results(choices: Choices, filter: Memo<Filter>, list: Remote<ProductPage>) -> impl IntoView {
    move || match list.get() {
        None => view! { <p class="card-note">"Chargement des produits…"</p> }.into_any(),
        Some(Err(_)) => {
            view! { <p class="card-note" role="alert">"Produits indisponibles."</p> }.into_any()
        }
        Some(Ok(list)) if list.total == 0 => {
            view! { <p class="card card-note">"Aucun produit ne correspond."</p> }.into_any()
        }
        Some(Ok(list)) => {
            let current = filter.get_untracked().page;
            let count = list.items.len();
            view! {
                <ProductTable items=list.items />
                <PageNumbers
                    current=current
                    size=PAGE_SIZE
                    shown=count
                    total=list.total
                    unit="produits"
                    on_go=move |page| choices.go(page)
                />
            }
            .into_any()
        }
    }
}
