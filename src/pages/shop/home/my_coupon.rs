use leptos::prelude::*;

use crate::{
    api,
    components::ui::{
        button_link::{ButtonLink, ButtonStyle},
        icon::Icon,
        status_message::StatusMessage,
    },
    data::models::Coupon,
    format,
};

/// Nothing is shown without a coupon.
#[component]
pub fn MyCoupon() -> impl IntoView {
    let coupon = LocalResource::new(api::shop::account::coupon);

    view! {
        {move || match coupon.get() {
            Some(Ok(Some(found))) => view! { <CouponBanner coupon=found /> }.into_any(),
            Some(Err(_)) => {
                view! {
                    <StatusMessage
                        text="Impossible de charger votre coupon."
                        retry=move |_| coupon.refetch()
                    />
                }
                    .into_any()
            }
            _ => ().into_any(),
        }}
    }
}

#[component]
fn CouponBanner(coupon: Coupon) -> impl IntoView {
    // "0.000" means that any order will do.
    let minimum = if coupon
        .min_order_amount
        .chars()
        .all(|c| matches!(c, '0' | '.'))
    {
        "sans minimum d'achat".to_owned()
    } else {
        format!("dès {}", format::price(&coupon.min_order_amount))
    };

    view! {
        <section class="container section" aria-label="Votre coupon">
            <div class="coupon-banner">
                <div>
                    <p class="eyebrow">"Votre coupon"</p>
                    <p class="coupon-code">{coupon.code}</p>
                    <p class="coupon-terms">
                        "−" {format::percent(&coupon.discount_percent)} " " {minimum}
                        " · jusqu'au " {format::day_month(&coupon.ends_at)}
                    </p>
                </div>
                <ButtonLink href="/coupons" style=ButtonStyle::Outline>
                    "Voir mes coupons"
                    <Icon name="arrow-right" />
                </ButtonLink>
            </div>
        </section>
    }
}
