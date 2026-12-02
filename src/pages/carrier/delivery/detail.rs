//! The whole delivery: title, time banner, then its parts.

use leptos::prelude::*;
use leptos_router::components::A;

use super::{Found, actions::Actions, client::ClientSection, parcel::ParcelSection};
use crate::{components::ui::icon::Icon, data::carrier_tour::Stop, format};

/// The banner under the title: how the time stands.
fn banner(stop: &Stop, now: &str) -> (bool, String) {
    if stop.ended() {
        return (false, stop.time_text().map_or_else(String::new, capital));
    }
    let promised = stop.time_text().unwrap_or_default();
    match stop.late_by(now) {
        Some(late) => (true, format!("Promise {promised} · en retard de {late}")),
        None => (false, format!("Promise {promised}")),
    }
}

fn capital(mut text: String) -> String {
    text[..1].make_ascii_uppercase();
    text
}

#[component]
pub fn Detail(stop: Stop, found: Found) -> impl IntoView {
    let now = String::from(js_sys::Date::new_0().to_iso_string());
    let (late_banner, banner_text) = banner(&stop, &now);
    let late = stop.late(&now);

    view! {
        <header class="delivery-head">
            <div class="container">
                <A href="/livreur" attr:class="delivery-back" attr:aria-label="Retour à la tournée">
                    <Icon name="chevron-left" />
                </A>
                <div>
                    <h1>{format!("Livraison n° {}", format::order_number(stop.id))}</h1>
                    <p>{stop.order_text()}</p>
                </div>
            </div>
        </header>
        <p class="delivery-banner" class:late=late_banner>
            <span class="container">
                <Icon name="clock" />
                {banner_text}
            </span>
        </p>
        <div class="container delivery-body">
            <ClientSection stop=stop.clone() />
            <ParcelSection stop=stop.clone() now=now late=late />
        </div>
        <Actions stop=stop late=late found=found />
    }
}
