use leptos::prelude::*;

use crate::format;

/// Current price, with the struck one during a promotion.
#[component]
pub fn Price(unit_price: String, promo_price: Option<String>) -> impl IntoView {
    let former = promo_price.is_some().then(|| format::price(&unit_price));
    let current = format::price(&promo_price.unwrap_or(unit_price));

    view! {
        <p class="price">
            <strong>{current}</strong>
            {former.map(|price| view! { <del>{price}</del> })}
        </p>
    }
}
