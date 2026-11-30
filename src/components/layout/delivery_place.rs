use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::shop::shopper::Shopper};

/// Where a client is delivered, from their profile. Large screens only.
#[component]
pub fn DeliveryPlace() -> impl IntoView {
    let shopper = expect_context::<Shopper>();

    move || {
        shopper.profile.get().map(|profile| {
            let place = [profile.governorate, profile.city]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", ");
            let place = match place.is_empty() {
                true => "Ajouter une adresse".to_owned(),
                false => place,
            };
            view! {
                <a class="header-place" href="/compte" title="Modifier dans mon compte">
                    <Icon name="map-pin" />
                    <span class="header-lines">
                        <small>"Livraison à"</small>
                        <strong>{place}</strong>
                    </span>
                </a>
            }
        })
    }
}
