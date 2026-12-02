//! The client to call and the place to reach.

use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::carrier_tour::Stop, format};

#[component]
pub fn ClientSection(stop: Stop) -> impl IntoView {
    let phone = stop.delivery_phone.clone();
    let place = stop
        .delivery_address
        .clone()
        .unwrap_or_else(|| "Adresse inconnue".to_owned());

    view! {
        <section aria-labelledby="delivery-client">
            <h2 id="delivery-client" class="delivery-label">"Client"</h2>
            <div class="delivery-card delivery-client">
                <span class="delivery-avatar" aria-hidden="true">
                    {format::initials(&stop.client_name)}
                </span>
                <div>
                    <h3>{stop.client_name.clone()}</h3>
                    <p>{phone.clone()}</p>
                </div>
                {phone
                    .map(|phone| {
                        view! {
                            <a
                                class="delivery-call"
                                href=format!("tel:{}", phone.replace(' ', ""))
                                aria-label="Appeler le client"
                            >
                                <Icon name="headphones" />
                            </a>
                        }
                    })}
            </div>
            <div class="delivery-card delivery-place">
                <Icon name="map-pin" />
                <div>
                    <h3>{place}</h3>
                    <p>{format!("Gouvernorat de {}", stop.governorate)}</p>
                </div>
            </div>
        </section>
    }
}
