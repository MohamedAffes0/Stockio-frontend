//! What is being ordered, and the button that orders it.

use leptos::prelude::*;

use crate::{
    components::ui::{form_notice::FormNotice, icon::Icon},
    data::{saving::Saving, shop::shopper::Shopper},
    format,
    pages::purchase::cart::totals::Totals,
};

/// Pictures shown before only counting.
const PICTURES: usize = 4;

fn price(millimes: i64) -> String {
    format::price(&format::amount(millimes))
}

#[component]
pub fn Recap(amounts: Memo<Option<Totals>>, saving: Saving) -> impl IntoView {
    let shopper = expect_context::<Shopper>();
    let read = move |value: fn(&Totals) -> Option<i64>| {
        amounts.with(|amounts| amounts.as_ref().and_then(value))
    };
    let units = move || {
        shopper
            .cart
            .with(|cart| cart.as_ref().map_or(0, |cart| cart.available_units()))
    };
    // Ordering is refused while a line cannot be served.
    let blocked = move || {
        shopper.cart.with(|cart| {
            cart.as_ref()
                .is_none_or(|cart| cart.items.iter().any(|item| !item.available))
        })
    };
    let pictures = move || {
        shopper.cart.with(|cart| {
            cart.iter()
                .flat_map(|cart| &cart.items)
                .take(PICTURES)
                .map(|item| (item.image.clone(), item.name.clone()))
                .collect::<Vec<_>>()
        })
    };

    view! {
        <section class="checkout-recap" aria-labelledby="recap-title">
            <h2 id="recap-title">
                <span class="step-number">"3"</span>
                "Récapitulatif"
            </h2>
            <div class="recap-card">
                <div class="recap-items">
                    <ul>
                        {move || {
                            pictures()
                                .into_iter()
                                .map(|(image, name)| {
                                    view! {
                                        <li>
                                            {match image {
                                                Some(source) => view! { <img src=crate::api::asset(&source) alt=name /> }.into_any(),
                                                None => view! { <Icon name="image" /> }.into_any(),
                                            }}
                                        </li>
                                    }
                                })
                                .collect_view()
                        }}
                    </ul>
                    <a href="/panier">{move || format::articles(units())}</a>
                </div>
                <dl>
                    <div>
                        <dt>"Articles"</dt>
                        <dd>{move || read(|t| Some(t.articles)).map(price)}</dd>
                    </div>
                    <div class="recap-discount">
                        <dt>"Promotions"</dt>
                        <dd>
                            {move || match read(|t| Some(t.promotions)) {
                                Some(0) | None => "—".to_owned(),
                                Some(amount) => format!("−{}", price(amount)),
                            }}
                        </dd>
                    </div>
                    <div class="recap-discount">
                        <dt>"Coupon"</dt>
                        <dd class:none=move || read(|t| t.coupon).is_none()>
                            {move || match read(|t| t.coupon) {
                                Some(amount) => format!("−{}", price(amount)),
                                None => "Aucun".to_owned(),
                            }}
                        </dd>
                    </div>
                    <div>
                        <dt>"Livraison"</dt>
                        <dd>
                            {move || match read(|t| t.shipping) {
                                Some(0) => "Offerte".to_owned(),
                                Some(fee) => price(fee),
                                None => "—".to_owned(),
                            }}
                        </dd>
                    </div>
                </dl>
            </div>
            <p class="recap-note">
                "Vous pouvez annuler votre commande tant qu'elle n'est pas expédiée."
            </p>
            <FormNotice notice=saving.notice />
            {move || {
                blocked()
                    .then(|| {
                        view! {
                            <p class="recap-blocked">
                                "Un article n'est plus disponible. " <a href="/panier">"Revoir le panier"</a>
                            </p>
                        }
                    })
            }}
            <div class="checkout-confirm">
                <p>
                    <span>"Total"</span>
                    <strong>{move || read(|t| t.total).map(price)}</strong>
                </p>
                <button
                    type="submit"
                    class="button button-primary"
                    disabled=move || blocked() || saving.sending.get()
                >
                    "Confirmer la commande"
                    <Icon name="arrow-right" />
                </button>
            </div>
        </section>
    }
}
