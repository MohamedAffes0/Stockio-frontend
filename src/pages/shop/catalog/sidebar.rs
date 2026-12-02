//! Categories with their number of products, large screens only.

use leptos::prelude::*;

use super::{Counts, Filter};
use crate::data::{categories::Categories, shop::links};

/// Categories listed before asking for the others.
const SHOWN: usize = 8;

#[component]
pub fn Sidebar(filter: Filter, counts: Counts, all_categories: RwSignal<bool>) -> impl IntoView {
    let categories = expect_context::<Categories>().0;
    let everything = filter.category.is_none() && filter.search.is_none();
    let selected = StoredValue::new(filter.category);
    let list = move || categories.get().and_then(Result::ok).unwrap_or_default();
    // A chosen category further down must stay visible.
    let all = move || {
        all_categories.get()
            || selected.with_value(|selected| {
                selected
                    .as_ref()
                    .is_some_and(|name| list().iter().skip(SHOWN).any(|c| &c.name == name))
            })
    };

    view! {
        <nav class="catalog-sidebar" aria-labelledby="sidebar-title">
            <h2 id="sidebar-title">"Catégories"</h2>
            <ul>
                <li class="catalog-everything">
                    <a href="/catalogue" aria-current=everything.then_some("page")>
                        "Toutes les catégories"
                        <span>{move || counts.all.get()}</span>
                    </a>
                </li>
                {move || {
                    let shown = if all() { usize::MAX } else { SHOWN };
                    list()
                        .into_iter()
                        .take(shown)
                        .map(|category| {
                            let id = category.id;
                            let current = selected
                                .with_value(|name| name.as_ref() == Some(&category.name));
                            view! {
                                <li>
                                    <a
                                        href=links::category(&category.name)
                                        aria-current=current.then_some("page")
                                    >
                                        {category.name.clone()}
                                        <span>
                                            {move || counts.by_category.with(|c| c.get(&id).copied())}
                                        </span>
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
            <Show when=move || { !all() && list().len() > SHOWN }>
                <button type="button" on:click=move |_| all_categories.set(true)>
                    "Voir les " {move || list().len()} " catégories"
                </button>
            </Show>
        </nav>
    }
}
