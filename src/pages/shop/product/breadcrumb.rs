use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::shop::links};

#[component]
pub fn Breadcrumb(category: Signal<Option<String>>, name: String) -> impl IntoView {
    view! {
        <nav class="breadcrumb" aria-label="Fil d'Ariane">
            <a href="/">"Accueil"</a>
            {move || {
                category
                    .get()
                    .map(|category| {
                        view! {
                            <Icon name="chevron-right" />
                            <a href=links::category(&category)>{category.clone()}</a>
                        }
                    })
            }}
            <Icon name="chevron-right" />
            <span aria-current="page">{name}</span>
        </nav>
    }
}
