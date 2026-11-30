use leptos::prelude::*;

use crate::{
    components::ui::icon::Icon,
    data::{categories::Categories, shop::links},
};

/// Only the first categories fit; the others are in the catalogue.
const SHOWN: usize = 9;

#[component]
pub fn CategoryNav() -> impl IntoView {
    view! {
        <nav class="category-nav" aria-label="Catégories">
            <div class="container">
                <a class="category-all" href="/catalogue">
                    <Icon name="menu" />
                    "Toutes les catégories"
                </a>
                <ul>
                    {move || {
                        Categories::names()
                            .into_iter()
                            .take(SHOWN)
                            .map(|name| {
                                let href = links::category(&name);
                                view! {
                                    <li>
                                        <a href=href>{name}</a>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ul>
                <a class="category-promotions" href="/promotions">
                    "Promotions"
                </a>
            </div>
        </nav>
    }
}
