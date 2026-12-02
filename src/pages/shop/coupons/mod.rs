//! `/coupons`: the coupons the client can still use.

mod card;
mod expiry;

use leptos::prelude::*;
use leptos_router::components::A;

use self::card::CouponCard;
use crate::{
    api,
    components::ui::{client_only::ClientOnly, icon::Icon, status_message::StatusMessage},
    data::{models::Coupon, shop::shopper::Shopper},
    format,
};

#[component]
pub fn CouponsPage() -> impl IntoView {
    view! {
        <ClientOnly refused="Seuls les comptes clients ont des coupons.">
            <Coupons />
        </ClientOnly>
    }
}

/// Personal coupons first, then those that end first.
fn sorted(mut coupons: Vec<Coupon>) -> Vec<Coupon> {
    coupons.sort_by(|a, b| {
        let key = |coupon: &Coupon| (coupon.client_id.is_none(), coupon.ends_at.clone());
        key(a).cmp(&key(b))
    });
    coupons
}

fn available(count: usize) -> String {
    let plural = if count > 1 { "s" } else { "" };
    format!("{count} disponible{plural}")
}

#[component]
fn Coupons() -> impl IntoView {
    let shopper = expect_context::<Shopper>();
    // The cart may have changed in another tab.
    shopper.cart_changed();
    let coupons = LocalResource::new(api::shop::coupons::usable);
    // After the promotions, as the minimum of a coupon is checked.
    let cart_total = Signal::derive(move || {
        shopper.cart.with(|cart| {
            cart.as_ref()
                .and_then(|cart| format::thousandths(&cart.total))
        })
    });
    let count = move || {
        coupons
            .get()
            .and_then(Result::ok)
            .map(|list| available(list.len()))
    };

    view! {
        <div class="coupons">
            <header class="coupons-heading">
                <div class="container">
                    <A href="/compte" attr:class="coupons-back" attr:aria-label="Mon compte">
                        <Icon name="chevron-left" />
                    </A>
                    <h1>"Mes coupons"</h1>
                    <p>{count}</p>
                </div>
            </header>
            <div class="container coupons-content">
                <p class="coupons-note">
                    "Un coupon s'utilise une seule fois. Si vous annulez la commande, il vous est rendu."
                </p>
                {move || match coupons.get() {
                    None => {
                        view! { <StatusMessage text="Chargement de vos coupons…" /> }.into_any()
                    }
                    Some(Err(_)) => {
                        view! {
                            <StatusMessage
                                text="Impossible de charger vos coupons."
                                retry=move |_| coupons.refetch()
                            />
                        }
                            .into_any()
                    }
                    Some(Ok(list)) if list.is_empty() => {
                        view! { <StatusMessage text="Aucun coupon disponible pour le moment." /> }
                            .into_any()
                    }
                    Some(Ok(list)) => {
                        let now = String::from(js_sys::Date::new_0().to_iso_string());
                        view! {
                            <ul class="coupons-list">
                                {sorted(list)
                                    .into_iter()
                                    .map(|coupon| {
                                        view! {
                                            <CouponCard
                                                coupon=coupon
                                                cart_total=cart_total
                                                now=now.clone()
                                            />
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        }
                            .into_any()
                    }
                }}
            </div>
        </div>
    }
}
