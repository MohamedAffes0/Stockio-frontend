use leptos::prelude::*;

use crate::{
    api::Remote,
    components::ui::{
        button_link::{ButtonLink, ButtonStyle},
        icon::Icon,
    },
    data::{
        categories::Categories,
        models::{Product, Recommendation},
    },
    format,
};

/// From `public/images/`.
const PHOTO: &str = "/images/hero.webp";

/// Governorates of Tunisia, all served.
const GOVERNORATES: usize = 24;

#[component]
pub fn Hero(
    product_count: Remote<u64>,
    recommendations: Remote<Vec<Recommendation>>,
) -> impl IntoView {
    view! {
        <section class="container hero" aria-labelledby="hero-title">
            <div class="hero-text">
                <p class="eyebrow">"Épicerie · Maison · High-tech"</p>
                <h1 id="hero-title">
                    "Le meilleur de la Tunisie, " <em>"livré chez vous."</em>
                </h1>
                <p class="hero-intro">
                    "Des produits choisis avec soin, des prix clairs en dinars et le paiement à la livraison, de Bizerte à Tataouine."
                </p>
                <div class="hero-actions">
                    <ButtonLink href="/catalogue" style=ButtonStyle::Primary>
                        "Découvrir le catalogue"
                        <Icon name="arrow-right" />
                    </ButtonLink>
                    <ButtonLink href="/promotions" style=ButtonStyle::Outline>
                        "Voir les promotions"
                    </ButtonLink>
                </div>
                <HeroStats product_count=product_count />
            </div>
            <div class="hero-media">
                <img src=PHOTO alt="Boutique Stockio sur un ordinateur portable, entre un chariot, un sac et des colis" />
                // The best AI suggestion is put forward.
                {move || {
                    recommendations
                        .get()
                        .and_then(Result::ok)
                        .and_then(|items| items.into_iter().next())
                        .map(|item| view! { <Highlight product=item.product /> })
                }}
            </div>
        </section>
    }
}

/// Figures of the catalogue; those not loaded are left out.
#[component]
fn HeroStats(product_count: Remote<u64>) -> impl IntoView {
    let categories = expect_context::<Categories>();
    let stat = |value: usize, label: &'static str| {
        view! {
            <div>
                <dt>{label}</dt>
                <dd>{value}</dd>
            </div>
        }
    };

    view! {
        <dl class="hero-stats">
            {move || {
                product_count
                    .get()
                    .and_then(Result::ok)
                    .map(|count| stat(count as usize, "produits au catalogue"))
            }}
            {move || {
                categories
                    .0
                    .get()
                    .and_then(Result::ok)
                    .map(|list| stat(list.len(), "catégories"))
            }}
            {stat(GOVERNORATES, "gouvernorats desservis")}
        </dl>
    }
}

#[component]
fn Highlight(product: Product) -> impl IntoView {
    let href = format!("/produits/{}", product.id);
    let image = product.images.first().cloned();
    let price = format::price(&product.promo_price.unwrap_or(product.unit_price));
    let discount = product
        .promo_percent
        .map(|percent| format!("−{}", format::percent(&percent)));

    view! {
        <a class="hero-highlight" href=href>
            {match image {
                Some(source) => view! { <img src=crate::api::asset(&source) alt="" /> }.into_any(),
                None => view! { <span class="image-placeholder"><Icon name="image" /></span> }.into_any(),
            }}
            <span class="hero-highlight-text">
                {product.name}
                <span>
                    <strong>{price}</strong>
                    <small>{discount}</small>
                </span>
            </span>
        </a>
    }
}
