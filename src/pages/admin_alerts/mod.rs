//! `/admin/alertes`: the alerts of the ML service, one file per part.

mod actions;
mod detail;
mod filters;
mod labels;
mod state;
mod stock_order;
mod table;

use leptos::{ev, prelude::*};

use self::{actions::Recompute, detail::Detail, filters::Filters, state::Page, table::AlertTable};
use super::admin_gate::AdminGate;
use crate::{
    api,
    components::ui::pager::Pager,
    data::admin::{alert::AlertPage, alert_filter::PAGE_SIZE, changes::AdminChanges},
    format::order_number,
};

#[component]
pub fn AdminAlertsPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Alerts />
        </AdminGate>
    }
}

#[component]
fn Alerts() -> impl IntoView {
    let menu = expect_context::<AdminChanges>();
    let page = Page::new(menu);
    let list = LocalResource::new(move || {
        page.track();
        api::admin::alerts::page(page.filter.get())
    });
    let state = LocalResource::new(move || {
        page.track();
        api::admin::stats::current_state()
    });
    let open = move || {
        let state = state.get()?.ok()?;
        let total = state.open_stock_alerts + state.open_delay_alerts;
        Some(format!("{} ouvertes · ", order_number(total)))
    };
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" {
            page.picked.set(None);
        }
    });
    on_cleanup(move || escape.remove());

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Alertes"</h1>
                    <p class="card-note">{open} "stock (M3) et livraisons (M4)"</p>
                </div>
                <Recompute page=page />
            </header>
            <p class="admin-notice" role="status">
                {move || page.notice.get()}
            </p>
            <Filters page=page />
            {move || match list.get() {
                None => view! { <p class="card-note">"Chargement des alertes…"</p> }.into_any(),
                Some(Err(_)) => {
                    view! { <p class="card-note" role="alert">"Alertes indisponibles."</p> }
                        .into_any()
                }
                Some(Ok(alerts)) => results(page, alerts).into_any(),
            }}
        </div>
    }
}

/// The table, and beside it the chosen alert.
fn results(page: Page, alerts: AlertPage) -> impl IntoView {
    let AlertPage { items, total } = alerts;
    let shown = items.len();
    if total == 0 {
        return view! { <p class="card card-note">"Aucune alerte pour ces filtres."</p> }
            .into_any();
    }
    let current = page.filter.get_untracked().page;
    let choices = StoredValue::new(items.clone());
    let chosen = move || {
        let picked = page.picked.get();
        choices.with_value(|alerts| {
            alerts
                .iter()
                .find(|alert| picked.is_none_or(|id| alert.id == id))
                .cloned()
        })
    };

    view! {
        <div class="alert-results">
            <div class="alert-list">
                <AlertTable page=page alerts=items />
                <Pager
                    current=current
                    size=PAGE_SIZE
                    shown=shown
                    total=total
                    label="Pages d'alertes"
                    on_go=move |to| page.turn(to)
                />
            </div>
            // On narrow screens, the panel only opens for a chosen alert.
            <div class="alert-backdrop" on:click=move |_| page.picked.set(None)></div>
            <aside
                class="card alert-detail"
                class:open=move || page.picked.get().is_some()
                aria-label="Détail de l'alerte"
            >
                {move || chosen().map(|alert| view! { <Detail page=page alert=alert /> })}
            </aside>
        </div>
    }
    .into_any()
}
