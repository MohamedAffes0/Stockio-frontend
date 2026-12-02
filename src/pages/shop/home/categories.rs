use leptos::prelude::*;

use crate::{
    components::ui::{
        category_item::CategoryItem, icon::Icon, section_header::SectionHeader,
        status_message::StatusMessage,
    },
    data::{categories::Categories, models::Category},
};

#[component]
pub fn CategoriesSection() -> impl IntoView {
    let categories = expect_context::<Categories>().0;

    view! {
        <section class="container section" aria-labelledby="categories-title">
            {move || match categories.get() {
                Some(Ok(list)) => view! { <CategoryList categories=list /> }.into_any(),
                other => {
                    view! {
                        <SectionHeader id="categories-title" title="Parcourir par catégorie" />
                        {match other {
                            None => view! { <StatusMessage text="Chargement des catégories…" /> }.into_any(),
                            _ => {
                                view! {
                                    <StatusMessage
                                        text="Impossible de charger les catégories."
                                        retry=move |_| categories.refetch()
                                    />
                                }
                                    .into_any()
                            }
                        }}
                    }
                        .into_any()
                }
            }}
        </section>
    }
}

#[component]
fn CategoryList(categories: Vec<Category>) -> impl IntoView {
    let subtitle = format!(
        "{} univers, de l'épicerie du quotidien à la high-tech.",
        categories.len()
    );

    view! {
        <SectionHeader id="categories-title" title="Parcourir par catégorie" subtitle=subtitle>
            <a class="more-link" href="/catalogue">
                "Tout voir"
                <Icon name="arrow-right" />
            </a>
        </SectionHeader>
        <ul class="category-list">
            {categories
                .into_iter()
                .map(|category| view! { <li><CategoryItem category=category /></li> })
                .collect_view()}
        </ul>
    }
}
