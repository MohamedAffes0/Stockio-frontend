//! One delivery of the tour.

use leptos::prelude::*;
use leptos_router::components::A;

use super::Tour;
use crate::{
    components::ui::icon::Icon, data::carrier_tour::Stop, pages::carrier::progress::ProgressButton,
};

/// A card: a click opens the delivery, the button starts or ends it.
#[component]
pub fn StopCard(stop: Stop, now: String, tour: Tour) -> impl IntoView {
    let (badge, late) = (stop.badge(&now), stop.late(&now));
    let started = stop.started();
    let open = !stop.ended();
    let id = stop.id;
    let place = stop
        .delivery_address
        .clone()
        .unwrap_or_else(|| stop.governorate.clone());
    let paid = stop.collect().is_none().then(|| stop.paid_text());

    view! {
        <li class="tour-card" class:current=started>
            <A href=format!("/livreur/livraison/{}", stop.id) attr:class="tour-card-link">
                <div class="tour-card-head">
                    <div>
                        <h2>{stop.client_name.clone()}</h2>
                        <p>{stop.order_text()}</p>
                    </div>
                    <span
                        class="tour-badge"
                        class:late=late
                        class:going=started && !late
                        class:failed=badge == "Échec"
                    >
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
                            view! { <span class="paid"><Icon name="credit-card" />{text}</span> }
                                .into_any()
                        }
                        _ => ().into_any(),
                    }}
                </p>
            </A>
            {if open && started && late {
                // The reason of the delay is asked on the detail page.
                view! {
                    <A href=format!("/livreur/livraison/{id}") attr:class="button button-primary tour-action">
                        "Terminer la livraison"
                        <Icon name="arrow-right" />
                    </A>
                }
                    .into_any()
            } else if open {
                view! {
                    <ProgressButton
                        id=id
                        started=started
                        done=Callback::new(move |_| tour.refetch())
                    />
                }
                    .into_any()
            } else {
                ().into_any()
            }}
        </li>
    }
}
