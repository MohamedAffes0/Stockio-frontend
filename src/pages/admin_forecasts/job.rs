//! Heading of the page, and until when the demand is forecast.

use leptos::prelude::*;

use crate::{
    api::Remote,
    components::ui::icon::Icon,
    data::{day::Day, forecast::ForecastList},
    format::month_name,
};

/// Said from the stored forecasts, those the page shows.
fn describe(list: &ForecastList) -> String {
    let until = list
        .last_forecast_date
        .as_deref()
        .and_then(Day::parse)
        .map_or_else(
            || "Aucune prévision pour l'instant".to_owned(),
            |day| {
                let (_, month, date) = day.parts();
                format!(
                    "Prévisions disponibles jusqu'au {date} {}",
                    month_name(month)
                )
            },
        );
    match &list.model_version {
        Some(model) => format!("{until} · modèle {model}"),
        None => until,
    }
}

#[component]
pub fn Job(list: Remote<ForecastList>) -> impl IntoView {
    view! {
        <header class="admin-page-head">
            <div>
                <h1>"Prévisions de la demande"</h1>
                <p class="card-note">
                    "Modèle M2 · ventes prévues par produit et par jour, sur 28 jours"
                </p>
            </div>
        </header>
        <p class="forecast-until">
            <Icon name="sparkle" />
            {move || match list.get() {
                None => "Prévisions…".to_owned(),
                Some(Ok(list)) => describe(&list),
                Some(Err(_)) => "Prévisions indisponibles.".to_owned(),
            }}
        </p>
    }
}
