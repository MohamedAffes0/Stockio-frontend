use leptos::prelude::*;

use super::{price::Price, promo_badge::PromoBadge, rating::Stars};
use crate::{components::ui::icon::Icon, data::models::Product};

#[component]
pub fn ProductCard(
    product: Product,
    #[prop(optional)] already_bought: bool,
    /// Why the product is suggested, written above its brand.
    #[prop(optional_no_strip)]
    reason: Option<&'static str>,
) -> impl IntoView {
    let href = format!("/produits/{}", product.id);
    let image = product.images.first().cloned();
    let add_label = format!("Ajouter {} au panier", product.name);

    view! {
        <article class="product-card" class:out-of-stock=!product.in_stock>
            <div class="product-media">
                // The title below is the link for keyboards and screen readers.
                <a href=href.clone() tabindex="-1" aria-hidden="true">
                    {match image {
                        Some(source) => view! { <img src=source alt="" loading="lazy" /> }.into_any(),
                        None => view! { <span class="image-placeholder"><Icon name="image" /></span> }
                            .into_any(),
                    }}
                </a>
                {product.promo_percent.map(|percent| view! { <PromoBadge percent=percent /> })}
                {already_bought.then(|| view! { <span class="bought-badge">"Déjà acheté"</span> })}
                {(!product.in_stock).then(|| view! { <span class="stock-badge">"Rupture de stock"</span> })}
                <button
                    type="button"
                    class="add-button"
                    aria-label=add_label
                    disabled=!product.in_stock
                >
                    <Icon name="plus" />
                </button>
            </div>
            {reason
                .map(|reason| {
                    view! {
                        <p class="product-reason">
                            <Icon name="sparkle" />
                            {reason}
                        </p>
                    }
                })}
            {product.brand.map(|brand| view! { <p class="product-brand">{brand}</p> })}
            <h3 class="product-name">
                <a href=href>{product.name}</a>
            </h3>
            {product.rating.map(|rating| view! { <Stars rating=rating /> })}
            <Price unit_price=product.unit_price promo_price=product.promo_price />
        </article>
    }
}
