//! Coupon, amounts and the way to the order.

mod coupon;

use leptos::prelude::*;

use self::coupon::CouponField;
use super::totals::Totals;
use crate::{
    components::ui::icon::Icon,
    data::{models::Coupon, shop::shopper::Shopper},
    format,
};

fn price(millimes: i64) -> String {
    format::price(&format::amount(millimes))
}

#[component]
pub fn Summary(
    amounts: Memo<Option<(u64, Totals)>>,
    coupon: RwSignal<Option<Coupon>>,
) -> impl IntoView {
    let shopper = expect_context::<Shopper>();
    let destination = move || match shopper
        .profile
        .get()
        .and_then(|profile| profile.governorate)
    {
        Some(governorate) => format!("Livraison vers {governorate}"),
        None => "Livraison".to_owned(),
    };
    // Ordering is refused while a line cannot be served.
    let blocked = move || {
        shopper.cart.with(|cart| {
            cart.as_ref()
                .is_none_or(|cart| cart.items.iter().any(|item| !item.available))
        })
    };
    // Only a coupon that applies goes on with the order.
    let order = move || {
        let applied = amounts.with(|amounts| {
            amounts
                .as_ref()
                .is_some_and(|(_, totals)| totals.coupon.is_some())
        });
        match coupon.get().filter(|_| applied) {
            Some(coupon) => format!("/commande?coupon={}", coupon.code),
            None => "/commande".to_owned(),
        }
    };
    let read = move |value: fn(&Totals) -> Option<i64>| {
        amounts.with(|amounts| amounts.as_ref().and_then(|(_, totals)| value(totals)))
    };
    let units = move || amounts.with(|amounts| amounts.as_ref().map_or(0, |(units, _)| *units));

    view! {
        <section class="cart-summary" aria-labelledby="summary-title">
            <h2 id="summary-title">"Récapitulatif"</h2>
            <CouponField amounts=amounts coupon=coupon />
            <dl>
                <div>
                    <dt>"Articles (" {units} ")"</dt>
                    <dd>{move || read(|t| Some(t.articles)).map(price)}</dd>
                </div>
                <div class="cart-discount">
                    <dt>"Promotions"</dt>
                    <dd>
                        {move || match read(|t| Some(t.promotions)) {
                            Some(0) | None => "—".to_owned(),
                            Some(amount) => format!("−{}", price(amount)),
                        }}
                    </dd>
                </div>
                <div class="cart-discount cart-coupon-line">
                    <dt>"Coupon"</dt>
                    <dd>
                        {move || match read(|t| t.coupon) {
                            Some(amount) => format!("−{}", price(amount)),
                            None => "—".to_owned(),
                        }}
                    </dd>
                </div>
                <div>
                    <dt>{destination}</dt>
                    <dd>
                        {move || match read(|t| t.shipping) {
                            Some(0) => "Offerte".to_owned(),
                            Some(fee) => price(fee),
                            None => "—".to_owned(),
                        }}
                    </dd>
                </div>
            </dl>
            <div class="cart-checkout">
                <p class="cart-total">
                    <span>"Total"</span>
                    <strong>{move || read(|t| t.total).map(price)}</strong>
                </p>
                {move || match blocked() {
                    true => {
                        view! {
                            <p class="cart-unavailable">
                                "Retirez ou réduisez les articles indisponibles pour commander."
                            </p>
                        }
                            .into_any()
                    }
                    false => {
                        view! {
                            <a class="button button-primary" href=order>
                                "Passer la commande"
                                <Icon name="arrow-right" />
                            </a>
                        }
                            .into_any()
                    }
                }}
            </div>
            <p class="cart-payment">
                <Icon name="banknote" />
                "Paiement à la livraison, carte, e-Dinar ou virement"
            </p>
        </section>
    }
}
