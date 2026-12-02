//! Heading of the page: until when the demand is forecast, and the computation
//! of new forecasts, followed until it ends.

use std::time::Duration;

use leptos::{prelude::*, task::spawn_local};

use super::state::Page;
use crate::{
    api::{self, Remote, admin::forecasts::Refresh},
    components::ui::icon::Icon,
    data::{admin::forecast::ForecastList, day::Day},
    format::month_name,
};

/// Between two readings of a running computation.
const POLL: Duration = Duration::from_secs(5);
/// Time the computation is given to start.
const START: Duration = Duration::from_secs(2);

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
pub fn Job(page: Page, list: Remote<ForecastList>) -> impl IntoView {
    let status = LocalResource::new(api::admin::forecasts::status);
    let running = move || status.get().is_some_and(|s| s.is_ok_and(|s| s.running));
    let sending = RwSignal::new(false);
    // A computation whose end has to be shown.
    let awaited = RwSignal::new(false);
    let answer = RwSignal::new(None::<&'static str>);
    let read_later = move |delay| set_timeout(move || status.refetch(), delay);

    Effect::new(move |_| {
        let Some(Ok(status)) = status.get() else {
            return;
        };
        if status.running {
            awaited.set(true);
            read_later(POLL);
        } else if awaited.get_untracked() {
            awaited.set(false);
            answer.set(Some("Calcul terminé."));
            page.reload();
        }
    });

    let relaunch = move |_| {
        sending.set(true);
        spawn_local(async move {
            match api::admin::forecasts::refresh().await {
                Refresh::Started => {
                    answer.try_set(Some("Calcul lancé : il prend quelques minutes."));
                    awaited.try_set(true);
                    read_later(START);
                }
                Refresh::Busy => {
                    answer.try_set(Some("Un calcul est déjà en cours."));
                    read_later(START);
                }
                Refresh::Failed => {
                    answer.try_set(Some("Le service de prévision ne répond pas."));
                }
            }
            sending.try_set(false);
        });
    };

    view! {
        <header class="admin-page-head">
            <div>
                <h1>"Prévisions de la demande"</h1>
                <p class="card-note">
                    "Modèle M2 · ventes prévues par produit et par jour, sur 28 jours"
                </p>
            </div>
            <button
                type="button"
                class="button button-primary"
                disabled=move || sending.get() || running()
                on:click=relaunch
            >
                {move || if running() { "Calcul en cours…" } else { "Relancer les prévisions" }}
            </button>
        </header>
        <p class="admin-notice" role="status">
            {move || answer.get()}
        </p>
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
