//! The alerts of the page, most severe first.

use leptos::prelude::*;

use super::{labels, state::Page};
use crate::{data::admin::alert::Alert, format};

#[component]
pub fn AlertTable(page: Page, alerts: Vec<Alert>) -> impl IntoView {
    let now = String::from(js_sys::Date::new_0().to_iso_string());
    let first = alerts.first().map(|alert| alert.id);

    view! {
        <table class="alert-table">
            <thead>
                <tr>
                    <th scope="col">"Gravité"</th>
                    <th scope="col">"Type"</th>
                    <th scope="col">"Concerne"</th>
                    <th scope="col">"Message"</th>
                    <th scope="col">"Créée"</th>
                </tr>
            </thead>
            <tbody>
                {alerts.into_iter().map(|alert| row(page, alert, first, &now)).collect_view()}
            </tbody>
        </table>
    }
}

fn row(page: Page, alert: Alert, first: Option<i64>, now: &str) -> impl IntoView + use<> {
    let id = alert.id;
    let (kind, model) = labels::kind(&alert.alert_type);
    let selected = move || page.picked.get().or(first) == Some(id);
    let created = format::age(&alert.created_at, now);
    let severity = format!("severity severity-{}", alert.severity);

    view! {
        <tr class:selected=selected on:click=move |_| page.picked.set(Some(id))>
            <td class="alert-severity">
                <span class=severity>{labels::severity(&alert.severity)}</span>
            </td>
            <td class="alert-type">{kind} " · " {model}</td>
            <td class="alert-subject">
                // The click reaches the row.
                <button type="button" aria-current=move || selected().to_string()>
                    <strong>{labels::subject(&alert)}</strong>
                    <span>{labels::details(&alert)}</span>
                </button>
            </td>
            <td class="alert-message">{alert.message}</td>
            <td class="alert-age">{created}</td>
        </tr>
    }
}
