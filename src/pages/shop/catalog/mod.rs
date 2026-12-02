//! `/catalogue`, optionally limited by `?categorie=` or `?q=`.

mod chips;
mod heading;
mod listing;
mod mobile_header;
mod results;
mod sidebar;

use std::collections::HashMap;

use futures_util::future::join_all;
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use self::{
    chips::CategoryChips, heading::Heading, listing::Listing, mobile_header::MobileHeader,
    results::Results, sidebar::Sidebar,
};
use crate::{api, components::ui::status_message::StatusMessage, data::categories::Categories};

/// What the address asks for.
#[derive(Clone, PartialEq)]
pub struct Filter {
    /// Name of the category.
    pub category: Option<String>,
    pub search: Option<String>,
}

/// Number of products on sale, in all and by category.
#[derive(Clone, Copy)]
pub struct Counts {
    pub all: Signal<Option<u64>>,
    pub by_category: Signal<HashMap<i32, u64>>,
}

impl Counts {
    fn load(categories: Categories) -> Self {
        let all = LocalResource::new(api::shop::catalog::product_count);
        let by_category = LocalResource::new(move || {
            let list = categories.0.get().and_then(Result::ok).unwrap_or_default();
            async move {
                let counts = join_all(list.into_iter().map(|category| async move {
                    Some((
                        category.id,
                        api::shop::catalog::category_count(category.id).await.ok()?,
                    ))
                }));
                counts
                    .await
                    .into_iter()
                    .flatten()
                    .collect::<HashMap<_, _>>()
            }
        });
        Self {
            all: Signal::derive(move || all.get()?.ok()),
            by_category: Signal::derive(move || by_category.get().unwrap_or_default()),
        }
    }
}

#[component]
pub fn CatalogPage() -> impl IntoView {
    let query = use_query_map();
    let filter = Memo::new(move |_| {
        let read = |key: &str| {
            query
                .read()
                .get(key)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        };
        Filter {
            category: read("categorie"),
            search: read("q"),
        }
    });
    let counts = Counts::load(expect_context::<Categories>());
    // Kept while moving from one category to another.
    let all_categories = RwSignal::new(false);

    view! {
        <div class="catalog">
            <MobileHeader total=counts.all />
            <CategoryChips filter=filter />
            {move || {
                view! {
                    <Filtered filter=filter.get() counts=counts all_categories=all_categories />
                }
            }}
        </div>
    }
}

/// Rebuilt for each filter.
#[component]
fn Filtered(filter: Filter, counts: Counts, all_categories: RwSignal<bool>) -> impl IntoView {
    let categories = expect_context::<Categories>().0;
    let listing = Listing::new();
    let wanted = StoredValue::new(filter.category.clone());
    // `None` while the categories load, `Some(None)` for an unknown name.
    let category_id = Memo::new(move |_| match wanted.get_value() {
        None => Some(Some(None)),
        Some(name) => {
            let list = categories.get()?;
            let found = list
                .ok()
                .and_then(|list| list.into_iter().find(|category| category.name == name));
            Some(found.map(|category| Some(category.id)))
        }
    });
    let search = StoredValue::new(filter.search.clone());

    view! {
        <div class="container section">
            <Heading filter=filter.clone() total=listing.total />
            <div class="catalog-columns">
                <Sidebar filter=filter counts=counts all_categories=all_categories />
                {move || match category_id.get() {
                    None => view! { <StatusMessage text="Chargement des produits…" /> }.into_any(),
                    Some(None) => {
                        view! { <StatusMessage text="Cette catégorie n'existe pas." /> }.into_any()
                    }
                    Some(Some(id)) => {
                        view! {
                            <Results listing=listing category_id=id search=search.get_value() />
                        }
                            .into_any()
                    }
                }}
            </div>
        </div>
    }
}
