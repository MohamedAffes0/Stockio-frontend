//! One coupon: the discount, its terms, and how far the cart is from them.

use leptos::prelude::*;

use super::expiry::expiry;
use crate::{components::ui::icon::Icon, data::models::Coupon, format};

#[component]
pub fn CouponCard(
    coupon: Coupon,
    /// In millimes, `None` until the cart is read.
    cart_total: Signal<Option<i64>>,
    now: String,
) -> impl IntoView {
    let personal = coupon.client_id.is_some();
    // 0 when any order will do.
    let minimum = format::thousandths(&coupon.min_order_amount).unwrap_or(0);
    let mut terms = match minimum {
        0 => "Sans minimum d'achat".to_owned(),
        _ => format!("Dès {} d'articles", format::price(&coupon.min_order_amount)),
    };
    if personal {
        terms.push_str(" · coupon personnel");
    }
    let discount = format!("−{}", format::percent(&coupon.discount_percent));
    let end = expiry(&coupon.ends_at, &now);
    let code = coupon.code;

    view! {
        <li class="coupon-card" class:personal=personal>
            <p class="coupon-card-discount">
                <strong>{discount}</strong>
                <span>"de remise"</span>
            </p>
            <div class="coupon-card-details">
                {personal
                    .then(|| {
                        view! {
                            <p class="coupon-card-gift">
                                <Icon name="sparkle" />
                                "Offert pour vous"
                            </p>
                        }
                    })}
                <h2>{code.clone()}</h2>
                <p class="coupon-card-terms">{terms}</p>
                {end
                    .map(|(sentence, soon)| {
                        view! {
                            <p class="coupon-card-end" class:soon=soon>
                                <Icon name="clock" />
                                {sentence}
                            </p>
                        }
                    })}
                {move || {
                    cart_total
                        .get()
                        .map(|total| {
                            view! { <Reach code=code.clone() minimum=minimum total=total /> }
                        })
                }}
            </div>
        </li>
    }
}

/// The way to use the coupon, or what the cart still misses.
#[component]
fn Reach(code: String, minimum: i64, total: i64) -> impl IntoView {
    if total >= minimum {
        // An empty cart reaches a coupon without minimum, with nothing to order.
        let (href, label) = match total {
            0 => ("/catalogue".to_owned(), "Parcourir le catalogue"),
            _ => (format!("/panier?coupon={code}"), "Utiliser maintenant"),
        };
        return view! {
            <a class="button button-primary" href=href>
                {label}
            </a>
        }
        .into_any();
    }
    // "52,100 / 100,000 TND"
    let reached = format::price(&format::amount(total));
    let sentence = format!(
        "Panier actuel : {} / {}",
        reached.trim_end_matches(" TND"),
        format::price(&format::amount(minimum))
    );

    view! {
        <div class="coupon-card-reach">
            <progress max=minimum value=total aria-label="Montant atteint"></progress>
            <p>{sentence}</p>
        </div>
    }
    .into_any()
}
