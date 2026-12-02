//! How far the cart is from free shipping.

use leptos::prelude::*;

use super::totals::Totals;
use crate::{api::ApiError, components::ui::icon::Icon, data::models::Shipping, format};

#[component]
pub fn ShippingProgress(
    amounts: Memo<Option<(u64, Totals)>>,
    shipping: LocalResource<Result<Shipping, ApiError>>,
) -> impl IntoView {
    move || {
        let threshold = shipping.get()?.ok()?.free_threshold;
        let limit = format::thousandths(&threshold)?;
        let (net, missing) = amounts.with(|amounts| {
            let (_, totals) = amounts.as_ref()?;
            Some((totals.net, totals.to_free_shipping?))
        })?;
        let text = match missing {
            0 => "Livraison offerte".to_owned(),
            missing => format!(
                "Plus que {} pour la livraison offerte",
                format::price(&format::amount(missing))
            ),
        };
        let reached = format::price(&format::amount(net));
        let reached = reached.trim_end_matches(" TND").to_owned();

        Some(view! {
            <div class="shipping-progress">
                <p>
                    <Icon name="truck" />
                    <strong>{text}</strong>
                    <span>{reached} " / " {format::price(&threshold)}</span>
                </p>
                <progress value=net.min(limit) max=limit aria-hidden="true"></progress>
            </div>
        })
    }
}
