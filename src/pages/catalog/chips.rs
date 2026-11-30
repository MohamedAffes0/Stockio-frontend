//! Categories in a scrolling row, where there is no room for the sidebar.

use leptos::prelude::*;

use super::Filter;
use crate::data::{categories::Categories, shop::links};

#[component]
pub fn CategoryChips(filter: Memo<Filter>) -> impl IntoView {
    view! {
        <nav class="catalog-chips" aria-label="Catégories">
            <ul class="container">
                <li>
                    <a
                        href="/catalogue"
                        aria-current=move || {
                            filter
                                .with(|f| f.category.is_none() && f.search.is_none())
                                .then_some("page")
                        }
                    >
                        "Tout"
                    </a>
                </li>
                <li>
                    // The category menu, which holds this link, is for large screens.
                    <a class="chip-promotions" href="/promotions">
                        "Promotions"
                    </a>
                </li>
                {move || {
                    Categories::names()
                        .into_iter()
                        .map(|name| {
                            let href = links::category(&name);
                            let label = name.clone();
                            let current = move || {
                                filter
                                    .with(|f| f.category.as_ref() == Some(&name))
                                    .then_some("page")
                            };
                            view! {
                                <li>
                                    <a href=href aria-current=current>
                                        {label}
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
        </nav>
    }
}
