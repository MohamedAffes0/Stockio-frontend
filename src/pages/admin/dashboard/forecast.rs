//! Until when the demand is forecast, and the button computing it again.

use leptos::{prelude::*, task::spawn_local};

use super::labels;
use crate::{
    api::{self, admin::forecasts::Refresh},
    components::ui::icon::Icon,
    data::{admin::dashboard::ForecastStatus, day::Day},
};

fn describe(status: &ForecastStatus) -> String {
    let until = status
        .forecast_to
        .as_deref()
        .and_then(Day::parse)
        .map_or_else(
            || "Aucune prévision".to_owned(),
            |day| format!("Prévisions jusqu'au {}", labels::short_day(day)),
        );
    match &status.model {
        Some(model) => format!("{until} · modèle {model}"),
        None => until,
    }
}

#[component]
pub fn Forecast() -> impl IntoView {
    let status = LocalResource::new(api::admin::forecasts::status);
    let sending = RwSignal::new(false);
    let answer = RwSignal::new(None::<&str>);

    let relaunch = move |_| {
        sending.set(true);
        spawn_local(async move {
            let said = match api::admin::forecasts::refresh().await {
                Refresh::Started => "Calcul lancé : il prend quelques minutes.",
                Refresh::Busy => "Un calcul est déjà en cours.",
                Refresh::Failed => "Le service de prévision ne répond pas.",
            };
            answer.try_set(Some(said));
            sending.try_set(false);
        });
    };

    view! {
        <footer class="forecast">
            <Icon name="sparkle" />
            <p>
                {move || match status.get() {
                    None => "Prévisions…".to_owned(),
                    Some(Ok(status)) => describe(&status),
                    Some(Err(_)) => "Service de prévision indisponible".to_owned(),
                }}
            </p>
            <button
                type="button"
                disabled=move || {
                    sending.get()
                        || status.get().is_some_and(|status| status.is_ok_and(|s| s.running))
                }
                on:click=relaunch
            >
                "Relancer"
            </button>
            <p class="forecast-answer" role="status">
                {move || answer.get()}
            </p>
        </footer>
    }
}
