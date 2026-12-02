//! Who delivers, and how to call them.

use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::models::Delivery, format};

/// Nothing is shown without a carrier.
#[component]
pub fn CarrierCard(delivery: Delivery) -> impl IntoView {
    let phone = delivery.carrier_phone;

    delivery.carrier_company.map(|company| {
        let call = format!("Appeler {company}");
        view! {
            <div class="order-box order-carrier">
                <span class="order-carrier-initials" aria-hidden="true">
                    {format::initials(&company)}
                </span>
                <p>
                    <strong>{company}</strong>
                    <small>"Votre société de livraison"</small>
                </p>
                {phone
                    .map(|phone| {
                        view! {
                            <a href=format!("tel:{}", phone.replace(' ', "")) aria-label=call>
                                <Icon name="headphones" />
                            </a>
                        }
                    })}
            </div>
        }
    })
}
