//! Category and order of the products.

use leptos::prelude::*;

use super::state::Page;
use crate::data::{admin::forecast::SORTS, categories::Categories};

#[component]
pub fn Filters(page: Page) -> impl IntoView {
    let categories = expect_context::<Categories>().0;
    let chosen = move || page.filter.get().category;
    let pick_category = move |event| {
        let category = event_target_value(&event).parse().ok();
        page.show(|filter| filter.category = category);
    };
    let pick_sort = move |event| {
        let value = event_target_value(&event);
        if let Some((sort, _)) = SORTS.iter().find(|(sort, _)| *sort == value) {
            page.show(|filter| filter.sort = sort);
        }
    };

    view! {
        <div class="forecast-selects">
            <select class="pill-select" aria-label="Catégorie" on:change=pick_category>
                <option value="">"Toutes les catégories"</option>
                {move || {
                    categories
                        .get()
                        .and_then(Result::ok)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|category| {
                            let id = category.id;
                            view! {
                                <option value=id selected=move || chosen() == Some(id)>
                                    {category.name}
                                </option>
                            }
                        })
                        .collect_view()
                }}
            </select>
            <select class="pill-select" aria-label="Tri" on:change=pick_sort>
                {SORTS
                    .map(|(sort, name)| {
                        view! {
                            <option
                                value=sort
                                selected=move || page.filter.get().sort == sort
                            >
                                {name}
                            </option>
                        }
                    })
                    .collect_view()}
            </select>
        </div>
    }
}
