//! Search, vehicle and zone of the list.

use std::time::Duration;

use leptos::prelude::*;

use super::Choices;
use crate::{
    api::Remote,
    components::ui::icon::Icon,
    data::{
        admin::carriers::{CarrierCounts, Vehicle},
        shop::profile_options::GOVERNORATES,
    },
    format::order_number,
};

/// Pause in the typing before the search is sent.
const TYPING: Duration = Duration::from_millis(300);

#[component]
pub fn Filters(choices: Choices, counts: Remote<CarrierCounts>) -> impl IntoView {
    view! {
        <div class="carrier-filters">
            <Search choices=choices />
            <nav class="admin-tabs" aria-label="Véhicule des livreurs">
                {vehicle_link(choices, counts, None)}
                {Vehicle::ALL.map(|vehicle| vehicle_link(choices, counts, Some(vehicle)))}
            </nav>
            <ZoneSelect choices=choices />
        </div>
    }
}

/// A vehicle nobody drives is not offered, unless it is the one chosen.
fn vehicle_link(
    choices: Choices,
    counts: Remote<CarrierCounts>,
    vehicle: Option<Vehicle>,
) -> impl IntoView {
    let count = move || {
        let counts = counts.get()?.ok()?;
        Some(vehicle.map_or(counts.all, |vehicle| vehicle.count(&counts)))
    };
    let href = match vehicle {
        Some(vehicle) => format!("/admin/livreurs?vehicule={}", vehicle.slug()),
        None => "/admin/livreurs".to_owned(),
    };

    view! {
        <a
            href=href
            hidden=move || {
                vehicle.is_some() && choices.vehicle.get() != vehicle && count() == Some(0)
            }
            aria-current=move || (choices.vehicle.get() == vehicle).then_some("page")
        >
            {vehicle.map_or("Tous", Vehicle::name)}
            " "
            <span>{move || count().map(order_number)}</span>
        </a>
    }
}

#[component]
fn Search(choices: Choices) -> impl IntoView {
    let waiting = StoredValue::new(None::<TimeoutHandle>);
    let cancel = move || {
        if let Some(handle) = waiting.get_value() {
            handle.clear();
        }
    };
    let typed = move |event| {
        let text = event_target_value(&event);
        cancel();
        waiting.set_value(set_timeout_with_handle(move || choices.search.set(text), TYPING).ok());
    };
    on_cleanup(cancel);

    view! {
        <label class="carrier-search">
            <Icon name="search" />
            <input
                type="search"
                aria-label="Rechercher un livreur"
                placeholder="Nom, société ou zone"
                on:input=typed
            />
        </label>
    }
}

#[component]
fn ZoneSelect(choices: Choices) -> impl IntoView {
    let pick = move |event| {
        let zone = event_target_value(&event);
        choices.zone.set((!zone.is_empty()).then_some(zone));
    };

    view! {
        <select class="pill-select" aria-label="Zone" on:change=pick>
            <option value="">"Zone : toutes"</option>
            {GOVERNORATES
                .map(|zone| {
                    view! {
                        <option
                            value=zone
                            selected=move || choices.zone.get().as_deref() == Some(zone)
                        >
                            {zone}
                        </option>
                    }
                })}
        </select>
    }
}
