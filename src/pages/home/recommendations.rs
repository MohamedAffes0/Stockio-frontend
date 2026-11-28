use leptos::{html, prelude::*};

use crate::{
    api::Remote,
    components::{
        product::product_card::ProductCard,
        ui::{icon::Icon, section_header::SectionHeader, status_message::StatusMessage},
    },
    data::models::Recommendation,
};

#[component]
pub fn RecommendationsSection(recommendations: Remote<Vec<Recommendation>>) -> impl IntoView {
    let list = NodeRef::<html::Ul>::new();
    // Moves by one screen of cards.
    let scroll = move |direction: i32| {
        if let Some(list) = list.get() {
            let step = f64::from(list.client_width() * direction);
            list.scroll_by_with_x_and_y(step, 0.0);
        }
    };
    // Without any suggestion (the ML service is stopped), the section is hidden.
    let hidden = move || matches!(recommendations.get(), Some(Ok(items)) if items.is_empty());

    view! {
        <div class="band" class:hidden=hidden>
            <section class="container section" aria-labelledby="recommendations-title">
                <p class="ai-badge">
                    <Icon name="sparkle" />
                    "Sélection IA"
                </p>
                <SectionHeader
                    id="recommendations-title"
                    title="Nos suggestions"
                    subtitle="Les produits appréciés en ce moment."
                >
                    <div class="carousel-arrows">
                        <button type="button" aria-label="Produits précédents" on:click=move |_| scroll(-1)>
                            <Icon name="chevron-left" />
                        </button>
                        <button type="button" aria-label="Produits suivants" on:click=move |_| scroll(1)>
                            <Icon name="chevron-right" />
                        </button>
                    </div>
                </SectionHeader>
                {move || match recommendations.get() {
                    None => view! { <StatusMessage text="Chargement des suggestions…" /> }.into_any(),
                    Some(Err(_)) => {
                        view! {
                            <StatusMessage
                                text="Impossible de charger les suggestions."
                                retry=move |_| recommendations.refetch()
                            />
                        }
                            .into_any()
                    }
                    Some(Ok(items)) => {
                        view! {
                            <ul class="product-carousel" node_ref=list>
                                {items
                                    .into_iter()
                                    .map(|item| {
                                        view! {
                                            <li>
                                                <ProductCard
                                                    product=item.product
                                                    already_bought=item.already_bought
                                                />
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        }
                            .into_any()
                    }
                }}
            </section>
        </div>
    }
}
