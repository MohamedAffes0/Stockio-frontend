//! "Complétez votre panier": the cart suggestions of the ML service.

use leptos::prelude::*;

use crate::{
    api,
    components::{product::product_card::ProductCard, ui::icon::Icon},
    data::{models::Recommendation, shop::shopper::Shopper},
};

const COUNT: usize = 3;

/// Why the product is suggested, as far as the answer tells.
fn reason(item: &Recommendation, shopper: Shopper) -> Option<String> {
    if item.already_bought {
        return Some("Déjà acheté".to_owned());
    }
    let related = item.related_to_product_id?;
    shopper.cart.with_untracked(|cart| {
        let line = cart
            .as_ref()?
            .items
            .iter()
            .find(|line| line.product_id == related)?;
        Some(format!("Souvent pris avec : {}", line.name))
    })
}

/// Hidden without any suggestion: the page does not depend on it.
#[component]
pub fn CartSuggestions(
    /// Products of the cart: a change asks for new suggestions.
    ids: Memo<Vec<i64>>,
) -> impl IntoView {
    let shopper = expect_context::<Shopper>();
    let suggestions = LocalResource::new(move || {
        ids.track();
        api::shop::recommendations::for_cart(COUNT)
    });

    move || {
        let items = suggestions.get()?.ok()?;
        if items.is_empty() {
            return None;
        }
        Some(view! {
            <section class="cart-suggestions" aria-labelledby="cart-suggestions-title">
                <p class="ai-badge">
                    <Icon name="sparkle" />
                    "Sélection IA"
                </p>
                <h2 id="cart-suggestions-title">"Complétez votre panier"</h2>
                <ul class="product-carousel">
                    {items
                        .into_iter()
                        .map(|item| {
                            let reason = reason(&item, shopper);
                            view! {
                                <li>
                                    <ProductCard product=item.product reason=reason />
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </section>
        })
    }
}
