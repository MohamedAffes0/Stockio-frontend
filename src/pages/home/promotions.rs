use leptos::prelude::*;

use crate::{
    api::Remote,
    components::{
        product::product_card::ProductCard,
        ui::{icon::Icon, section_header::SectionHeader, status_message::StatusMessage},
    },
    data::models::Product,
    format,
};

#[component]
pub fn PromotionsSection(promotions: Remote<Vec<Product>>) -> impl IntoView {
    view! {
        <section class="container section" aria-labelledby="promotions-title">
            {move || {
                let loaded = promotions.get();
                let products = loaded.clone().and_then(Result::ok).unwrap_or_default();
                // The first one to end; ISO dates sort as text.
                let end = products
                    .iter()
                    .filter_map(|product| product.promo_ends_at.as_deref())
                    .min()
                    .map(format::day_month);

                view! {
                    <SectionHeader
                        id="promotions-title"
                        title="Promotions du moment"
                        subtitle="Des remises sur une sélection limitée, tant qu'il y a du stock."
                    >
                        {end
                            .map(|date| {
                                view! {
                                    <p class="promo-end">
                                        <Icon name="clock" />
                                        "Jusqu'au " {date}
                                    </p>
                                }
                            })}
                        <a class="more-link" href="/promotions">
                            "Tout voir"
                            <Icon name="arrow-right" />
                        </a>
                    </SectionHeader>
                    {match loaded {
                        None => view! { <StatusMessage text="Chargement des promotions…" /> }.into_any(),
                        Some(Err(_)) => {
                            view! {
                                <StatusMessage
                                    text="Impossible de charger les promotions."
                                    retry=move |_| promotions.refetch()
                                />
                            }
                                .into_any()
                        }
                        Some(Ok(_)) if products.is_empty() => {
                            view! { <StatusMessage text="Aucune promotion en ce moment." /> }.into_any()
                        }
                        Some(Ok(_)) => {
                            view! {
                                <ul class="product-grid">
                                    {products
                                        .into_iter()
                                        .map(|product| view! { <li><ProductCard product=product /></li> })
                                        .collect_view()}
                                </ul>
                            }
                                .into_any()
                        }
                    }}
                }
            }}
        </section>
    }
}
