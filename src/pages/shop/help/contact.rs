//! Ways to reach the customer service, and the carrier of a parcel on its way.

use leptos::prelude::*;
use leptos_router::location::Url;

use crate::{
    components::ui::icon::Icon,
    data::{models::Delivery, shop::support},
};

fn dial(phone: &str) -> String {
    format!("tel:{}", phone.replace(' ', ""))
}

#[component]
pub fn Contact(
    /// `90 698`, for the order concerned.
    number: Option<String>,
    /// Only while the parcel is on its way.
    carrier: Option<Delivery>,
) -> impl IntoView {
    let mail = match &number {
        Some(number) => format!(
            "mailto:{}?subject={}",
            support::EMAIL,
            Url::escape(&format!("Commande n° {number}"))
        ),
        None => format!("mailto:{}", support::EMAIL),
    };
    let carrier = carrier.and_then(|delivery| {
        let name = delivery
            .carrier_company
            .unwrap_or_else(|| "Transporteur".to_owned());
        Some((name, delivery.carrier_phone?))
    });

    view! {
        <section class="help-contact" aria-labelledby="help-contact-title">
            <h2 id="help-contact-title">"Nous contacter"</h2>
            {number
                .map(|number| {
                    view! {
                        <p class="help-reminder">"Indiquez le numéro de commande : " {number}</p>
                    }
                })}
            <ul>
                {carrier
                    .map(|(name, phone)| {
                        view! {
                            <li>
                                <a href=dial(&phone)>
                                    <Icon name="truck" />
                                    <span>
                                        <strong>"Appeler " {name}</strong>
                                        <small>{phone.clone()}</small>
                                    </span>
                                </a>
                            </li>
                        }
                    })}
                <li>
                    <a href=dial(support::PHONE)>
                        <Icon name="headphones" />
                        <span>
                            <strong>"Appeler le service client"</strong>
                            <small>{support::PHONE}</small>
                        </span>
                    </a>
                </li>
                <li>
                    <a href=mail>
                        <Icon name="mail" />
                        <span>
                            <strong>"Écrire au service client"</strong>
                            <small>{support::EMAIL}</small>
                        </span>
                    </a>
                </li>
            </ul>
        </section>
    }
}
