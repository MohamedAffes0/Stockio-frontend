//! The coupon code, checked against the coupons of the client.

use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};
use leptos_router::hooks::use_query_map;

use super::price;
use crate::{api, data::models::Coupon, pages::purchase::cart::totals::Totals};

#[component]
pub fn CouponField(
    amounts: Memo<Option<(u64, Totals)>>,
    coupon: RwSignal<Option<Coupon>>,
) -> impl IntoView {
    let code = RwSignal::new(String::new());
    let checking = RwSignal::new(false);
    let refused = RwSignal::new(None::<&'static str>);

    let apply = move || {
        let typed = code.get_untracked().trim().to_uppercase();
        refused.set(None);
        if typed.is_empty() {
            return coupon.set(None);
        }
        checking.set(true);
        spawn_local(async move {
            let found = api::shop::coupons::find(&typed).await;
            // The user may have left the page meanwhile.
            checking.try_set(false);
            match found {
                Ok(Some(found)) => {
                    coupon.try_set(Some(found));
                }
                Ok(None) => {
                    coupon.try_set(None);
                    refused.try_set(Some("Ce code n'est pas valable."));
                }
                Err(_) => {
                    refused.try_set(Some("Vérification impossible pour le moment."));
                }
            }
        });
    };

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        apply();
    };

    // `?coupon=` carries the code chosen on the coupons page.
    if let Some(chosen) = use_query_map().get_untracked().get("coupon") {
        code.set(chosen);
        apply();
    }

    // Follows the cart: the minimum may be reached later.
    let error = move || {
        if let Some(reason) = refused.get() {
            return Some(reason.to_owned());
        }
        let minimum = coupon.get()?.min_order_amount;
        let missing =
            amounts.with(|amounts| amounts.as_ref().and_then(|(_, t)| t.coupon_missing))?;
        Some(format!(
            "Valable dès {} d'articles. Il vous manque {}.",
            crate::format::price(&minimum),
            price(missing)
        ))
    };
    let success = move || {
        let applied =
            amounts.with(|amounts| amounts.as_ref().is_some_and(|(_, t)| t.coupon.is_some()));
        let coupon = coupon
            .get()
            .filter(|_| applied && refused.get().is_none())?;
        Some(format!(
            "−{} appliqué.",
            crate::format::percent(&coupon.discount_percent)
        ))
    };

    view! {
        <form class="cart-coupon" on:submit=submit>
            <label for="coupon">"Code coupon"</label>
            <input
                id="coupon"
                type="text"
                autocomplete="off"
                autocapitalize="characters"
                class:invalid=move || error().is_some()
                aria-invalid=move || error().is_some().to_string()
                aria-describedby="coupon-message"
                bind:value=code
            />
            <button type="submit" class="button button-outline" disabled=checking>
                "Appliquer"
            </button>
            <p id="coupon-message" role="status" class:cart-coupon-ok=move || error().is_none()>
                {move || error().or_else(success)}
            </p>
        </form>
    }
}
