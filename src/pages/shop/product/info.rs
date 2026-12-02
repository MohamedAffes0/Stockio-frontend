//! Right column: name, price, stock, purchase and details of the product.

use leptos::prelude::*;

use super::{add_to_cart::AddToCart, promises::Promises, specs::Specs};
use crate::{
    api::Remote,
    components::product::{price::Price, rating::FiveStars},
    data::models::{Product, Reviews},
    format,
};

#[component]
pub fn ProductInfo(
    product: Product,
    category: Signal<Option<String>>,
    reviews: Remote<Reviews>,
) -> impl IntoView {
    let sku = format!("Réf. {}", product.sku);
    let promotion = product.promo_percent.as_deref().map(|percent| {
        let end = product
            .promo_ends_at
            .as_deref()
            .map(|date| format!(" jusqu'au {}", format::day_month(date)));
        format!("−{}{}", format::percent(percent), end.unwrap_or_default())
    });
    let (stock, class) = match product.in_stock {
        true => ("En stock", "stock-state available"),
        false => ("Rupture de stock", "stock-state"),
    };
    let purchase = product.clone();
    let details = product.clone();

    view! {
        <div class="product-info">
            <p class="product-brand">{product.brand}</p>
            <h1>{product.name}</h1>
            <div class="product-meta">
                {move || {
                    let reviews = reviews.get()?.ok()?;
                    let average = reviews.average?;
                    let figure = format!("{average:.1}").replace('.', ",");
                    let notes = if reviews.total < 2 { "note" } else { "notes" };
                    Some(
                        view! {
                            <a href="#avis">
                                <FiveStars average=average />
                                <strong>{figure}</strong>
                                <span>"· " {reviews.total} " " {notes}</span>
                            </a>
                        },
                    )
                }}
                <span>{sku}</span>
            </div>
            <Price unit_price=product.unit_price promo_price=product.promo_price />
            {promotion.map(|text| view! { <p class="product-promotion">{text}</p> })}
            <p class=class>{stock}</p>
            {product
                .description
                .filter(|text| !text.trim().is_empty())
                .map(|text| view! { <p class="product-description">{text}</p> })}
            <AddToCart product=purchase />
            <Promises />
            <Specs product=details category=category />
        </div>
    }
}
