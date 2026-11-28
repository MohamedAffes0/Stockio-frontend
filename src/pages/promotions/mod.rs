//! `/promotions`: every product with a running promotion.

mod listing;

use leptos::prelude::*;

use self::listing::Listing;
use crate::{
    components::{
        product::product_card::ProductCard,
        ui::{
            button_link::{ButtonLink, ButtonStyle},
            icon::Icon,
            load_more::LoadMore,
            status_message::StatusMessage,
        },
    },
    data::models::Product,
    format,
};

#[component]
pub fn PromotionsPage() -> impl IntoView {
    let listing = Listing::new();
    listing.load_more();
    let total = Memo::new(move |_| listing.total());
    let shown = Signal::derive(move || listing.items.with(Vec::len) as u64);

    view! {
        <div class="container section">
            <header class="promotions-heading">
                <nav class="breadcrumb" aria-label="Fil d'Ariane">
                    <a href="/">"Accueil"</a>
                    <Icon name="chevron-right" />
                    <span aria-current="page">"Promotions"</span>
                </nav>
                <h1>"Promotions du moment"</h1>
                <p>
                    {move || {
                        total
                            .get()
                            .map(|total| format!("{} en promotion · ", format::products(total)))
                    }}
                    "prix en TND, tant qu'il y a du stock"
                </p>
            </header>
            <ul class="listing-grid promotions-grid">
                <For
                    each=move || listing.items.get()
                    key=|product| product.id
                    children=|product| view! { <Discounted product=product /> }
                />
            </ul>
            {move || {
                if listing.failed.get() {
                    view! {
                        <StatusMessage
                            text="Impossible de charger les promotions."
                            retry=move |_| listing.load_more()
                        />
                    }
                        .into_any()
                } else {
                    match total.get() {
                        None => {
                            view! { <StatusMessage text="Chargement des promotions…" /> }.into_any()
                        }
                        Some(0) => view! { <NoPromotion /> }.into_any(),
                        Some(all) => {
                            view! {
                                <LoadMore
                                    shown=shown
                                    total=Signal::derive(move || all)
                                    loading=listing.loading
                                    on_more=move |_| listing.load_more()
                                />
                            }
                                .into_any()
                        }
                    }
                }
            }}
        </div>
    }
}

/// A card and the last day of its promotion.
#[component]
fn Discounted(product: Product) -> impl IntoView {
    let end = product.promo_ends_at.as_deref().map(format::day_month);

    view! {
        <li>
            <ProductCard product=product />
            {end
                .map(|date| {
                    view! {
                        <p class="promotion-end">
                            <Icon name="clock" />
                            "Jusqu'au "
                            {date}
                        </p>
                    }
                })}
        </li>
    }
}

#[component]
fn NoPromotion() -> impl IntoView {
    view! {
        <div class="promotions-empty">
            <StatusMessage text="Aucune promotion en ce moment." />
            <ButtonLink href="/catalogue" style=ButtonStyle::Primary>
                "Voir le catalogue"
                <Icon name="arrow-right" />
            </ButtonLink>
        </div>
    }
}
