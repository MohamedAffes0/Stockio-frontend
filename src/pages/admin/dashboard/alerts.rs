//! One open alert of each kind, then the state of the forecasts.

use leptos::prelude::*;

use super::{Compared, forecast::Forecast};
use crate::{
    api::{self, ApiError, Remote},
    data::admin::alert::Alert,
    format::order_number,
};

/// Type, name, and the page that deals with it.
const KINDS: [(&str, &str, &str, &str); 3] = [
    (
        "stockout_risk",
        "Rupture",
        "Voir les produits",
        "/admin/produits",
    ),
    (
        "delivery_delay_risk",
        "Retard",
        "Voir les livraisons",
        "/admin/livraisons",
    ),
    (
        "overstock",
        "Surstock",
        "Voir les produits",
        "/admin/produits",
    ),
];

async fn first_of_each() -> Result<Vec<Alert>, ApiError> {
    let mut found = Vec::new();
    for (kind, ..) in KINDS {
        found.extend(api::admin::alerts::first(kind).await?);
    }
    Ok(found)
}

#[component]
pub fn Alerts(overview: Remote<Compared>) -> impl IntoView {
    let alerts = LocalResource::new(first_of_each);
    let total = move || {
        let state = overview.get()?.ok()?.current.current;
        let open = state.open_stock_alerts + state.open_delay_alerts;
        Some(format!(" ({})", order_number(open)))
    };

    view! {
        <section class="card alerts">
            <header class="card-head">
                <h2>"Alertes de l'IA"</h2>
                <a href="/admin/alertes">"Tout voir" {total}</a>
            </header>
            {move || match alerts.get() {
                None => view! { <p class="card-note">"Chargement…"</p> }.into_any(),
                Some(Err(_)) => {
                    view! { <p class="card-note" role="alert">"Alertes indisponibles."</p> }
                        .into_any()
                }
                Some(Ok(alerts)) if alerts.is_empty() => {
                    view! { <p class="card-note">"Aucune alerte ouverte."</p> }.into_any()
                }
                Some(Ok(alerts)) => {
                    view! { <ul>{alerts.into_iter().map(item).collect_view()}</ul> }.into_any()
                }
            }}
            <Forecast />
        </section>
    }
}

fn item(alert: Alert) -> impl IntoView {
    let (_, kind, action, href) = KINDS
        .into_iter()
        .find(|(kind, ..)| *kind == alert.alert_type)
        .unwrap_or(("", "Alerte", "Voir les alertes", "/admin/alertes"));
    let severity = match alert.severity.as_str() {
        "critical" => "Critique",
        "warning" => "Attention",
        _ => "Information",
    };
    let subject = alert
        .entity_name
        .unwrap_or_else(|| format!("Livraison n° {}", order_number(alert.entity_id)));

    view! {
        <li class:critical=alert.severity == "critical">
            <p class="alert-kind">
                <strong>{severity}</strong>
                " · "
                {kind}
            </p>
            <h3>{subject}</h3>
            <p>{alert.message}</p>
            <a class="button button-outline" href=href>
                {action}
            </a>
        </li>
    }
}
