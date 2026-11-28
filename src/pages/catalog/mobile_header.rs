//! Title and cart of small screens, in place of the site header.

use leptos::prelude::*;

use crate::components::ui::icon::Icon;

#[component]
pub fn MobileHeader() -> impl IntoView {
    view! {
        <div class="catalog-mobile-header">
            <div class="container">
                <p class="catalog-mobile-title" aria-hidden="true">
                    "Catalogue"
                </p>
                <a href="/panier" aria-label="Panier">
                    <Icon name="shopping-bag" />
                </a>
            </div>
        </div>
    }
}
