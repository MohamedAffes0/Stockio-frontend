use leptos::prelude::*;

use crate::{
    api::Remote,
    components::ui::{
        button_link::{ButtonLink, ButtonStyle},
        icon::Icon,
    },
    data::{categories::Categories, models::Product},
    format,
};

/// Put a file in `public/images/` and write its path here, e.g. "/images/hero.webp".
const PHOTO: Option<&str> = None;

/// Governorates of Tunisia, all served.
const GOVERNORATES: usize = 24;

#[component]
pub fn Hero(product_count: Remote<u64>, promotions: Remote<Vec<Product>>) -> impl IntoView {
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
                {PHOTO
                    .map(|source| {
                        view! {
                            <img src=source alt="Huile d'olive, dattes et oranges de Tunisie" />
                        }
                    })}
                // The latest promotion is put forward.
                {move || {
                    promotions
                        .get()
                        .and_then(Result::ok)
                        .and_then(|products| products.into_iter().next())
                        .map(|product| view! { <Highlight product=product /> })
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
                Some(source) => view! { <img src=source alt="" /> }.into_any(),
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
