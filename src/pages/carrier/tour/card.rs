//! One delivery of the tour.

use leptos::{prelude::*, task::spawn_local};

use super::Tour;
use crate::{api, components::ui::icon::Icon, data::carrier_tour::Stop};

/// A card; the carrier starts then ends the delivery from it.
#[component]
pub fn StopCard(stop: Stop, now: String, tour: Tour) -> impl IntoView {
    let busy = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let (badge, late) = (stop.badge(&now), stop.late(&now));
    let started = stop.started();
    let open = !stop.ended();
    let id = stop.id;
    let (label, next) = if started {
        ("Terminer la livraison", "delivered")
    } else {
        ("Démarrer la livraison", "in_transit")
    };
    let advance = move |_| {
        busy.set(true);
        failed.set(false);
        spawn_local(async move {
            match api::user::tour::progress(id, next).await {
                Ok(()) => tour.refetch(),
                Err(_) => failed.set(true),
            }
            busy.set(false);
        });
    };
    let place = stop
        .delivery_address
        .clone()
        .unwrap_or_else(|| stop.governorate.clone());
    let paid = stop.collect().is_none().then(|| stop.paid_text());

    view! {
        <li class="tour-card" class:current=started>
            <div class="tour-card-head">
                <div>
                    <h2>{stop.client_name.clone()}</h2>
                    <p>{stop.order_text()}</p>
                </div>
                <span class="tour-badge" class:late=late class:going=started && !late class:failed=badge == "Échec">
                    {badge}
                </span>
            </div>
            <p class="tour-place">
                <Icon name="map-pin" />
                <span>{place}</span>
            </p>
            <p class="tour-facts">
                <span class:late=late>
                    <Icon name="clock" />
                    {stop.time_text()}
                </span>
                {stop.km_text().map(|km| view! { <span><Icon name="truck" />{km}</span> })}
                {match (stop.collect(), paid) {
                    (Some(due), _) => view! { <span><Icon name="banknote" />{due}</span> }.into_any(),
                    (None, Some(text)) => {
                        view! { <span class="paid"><Icon name="credit-card" />{text}</span> }.into_any()
                    }
                    _ => ().into_any(),
                }}
            </p>
            {open
                .then(|| {
                    view! {
                        <button
                            type="button"
                            class="button tour-action"
                            class:button-primary=started
                            class:button-outline=!started
                            disabled=move || busy.get()
                            on:click=advance
                        >
                            {label}
                            <Icon name="arrow-right" />
                        </button>
                        <p class="tour-error" role="alert" hidden=move || !failed.get()>
                            "Action impossible, réessayez."
                        </p>
                    }
                })}
        </li>
    }
}
