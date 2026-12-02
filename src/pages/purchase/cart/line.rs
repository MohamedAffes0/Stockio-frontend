//! One product of the cart.

use std::collections::HashMap;

use leptos::prelude::*;

use crate::{
    api,
    components::ui::{form_notice::FormNotice, icon::Icon},
    data::{
        saving::Saving,
        shop::{cart::CartItem, shopper::Shopper},
    },
    format,
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        409 => Some("Stock insuffisant pour cette quantité."),
        404 => Some("Ce produit n'est plus en vente."),
        _ => None,
    }
}

#[component]
pub fn Line(product_id: i64, brands: RwSignal<HashMap<i64, String>>) -> impl IntoView {
    let shopper = expect_context::<Shopper>();
    let saving = Saving::new();
    // Follows the cart without rebuilding the line.
    let item = Memo::new(move |_| {
        shopper.cart.with(|cart| {
            let items = &cart.as_ref()?.items;
            items
                .iter()
                .find(|item| item.product_id == product_id)
                .cloned()
        })
    });
    let change = move |request: Option<i32>| {
        let task = async move {
            match request {
                Some(quantity) => {
                    shopper.set_cart(api::shop::cart::set_quantity(product_id, quantity).await?);
                }
                None => {
                    api::shop::cart::remove(product_id).await?;
                    shopper.cart_changed();
                }
            }
            Ok(())
        };
        saving.run(task, "Panier mis à jour.", refused);
    };
    let quantity = move || item.get().map_or(0, |item| item.quantity);
    let busy = move || saving.sending.get();
    let href = format!("/produits/{product_id}");

    view! {
        <li class="cart-line">
            {move || item.get().map(|item| view! { <Picture item=item /> })}
            <div class="cart-line-details">
                {move || {
                    brands
                        .with(|brands| brands.get(&product_id).cloned())
                        .map(|brand| view! { <p class="product-brand">{brand}</p> })
                }}
                <h2>
                    <a href=href>{move || item.get().map(|item| item.name)}</a>
                </h2>
                {move || item.get().map(|item| view! { <UnitPrice item=item /> })}
                <div class="cart-line-actions">
                    <div class="quantity" role="group" aria-label="Quantité">
                        <button
                            type="button"
                            aria-label="Retirer une unité"
                            disabled=move || { busy() || quantity() <= 1 }
                            on:click=move |_| change(Some(quantity() - 1))
                        >
                            "−"
                        </button>
                        <output aria-live="polite">{quantity}</output>
                        <button
                            type="button"
                            aria-label="Ajouter une unité"
                            disabled=busy
                            on:click=move |_| change(Some(quantity() + 1))
                        >
                            "+"
                        </button>
                    </div>
                    <button type="button" class="cart-remove" disabled=busy on:click=move |_| change(None)>
                        "Retirer"
                    </button>
                </div>
                // A success shows in the amounts: only failures are written.
                {move || {
                    matches!(saving.notice.get(), Some(Err(_)))
                        .then(|| view! { <FormNotice notice=saving.notice /> })
                }}
            </div>
            {move || item.get().map(|item| view! { <LineTotal item=item /> })}
        </li>
    }
}

#[component]
fn Picture(item: CartItem) -> impl IntoView {
    view! {
        <span class="cart-picture">
            {match item.image {
                Some(source) => view! { <img src=crate::api::asset(&source) alt="" /> }.into_any(),
                None => view! { <Icon name="image" /> }.into_any(),
            }}
        </span>
    }
}

fn discounted(item: &CartItem) -> bool {
    format::thousandths(&item.promo_percent).is_some_and(|percent| percent > 0)
}

/// Price of one unit, with the promotion.
#[component]
fn UnitPrice(item: CartItem) -> impl IntoView {
    let discounted = discounted(&item);
    let unit = discounted
        .then(|| format::line_total(&item.unit_price, Some(&item.promo_percent), 1))
        .flatten()
        .unwrap_or(item.unit_price);

    view! {
        <p class="cart-unit">
            {format::price(&unit)} " l'unité"
            {discounted
                .then(|| view! { <span class="cart-promo">"−" {format::percent(&item.promo_percent)}</span> })}
        </p>
        {(!item.available)
            .then(|| {
                view! {
                    <p class="cart-unavailable">
                        "Indisponible en cette quantité : non compté dans le total."
                    </p>
                }
            })}
    }
}

#[component]
fn LineTotal(item: CartItem) -> impl IntoView {
    let former = discounted(&item).then(|| format::price(&item.subtotal));

    view! {
        <p class="cart-line-total">
            <strong>{format::price(&item.total)}</strong>
            {former.map(|price| view! { <del>{price}</del> })}
        </p>
    }
}
