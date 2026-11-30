//! `/admin/previsions`: the demand forecast by the ML service.

mod chart;
mod curve;
mod filters;
mod job;
mod state;
mod table;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use self::{chart::DemandChart, filters::Filters, job::Job, state::Page, table::ForecastTable};
use super::admin_gate::AdminGate;
use crate::{
    api::{self, Remote},
    components::ui::pager::Pager,
    data::admin::{
        changes::AdminChanges,
        forecast::{ForecastList, PAGE_SIZE},
    },
};

#[component]
pub fn AdminForecastsPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Forecasts />
        </AdminGate>
    }
}

#[component]
fn Forecasts() -> impl IntoView {
    // `?produit=12` opens the curve of a product, as the alerts link to it.
    let asked = use_query_map()
        .with_untracked(|query| query.get("produit"))
        .and_then(|id| id.parse().ok());
    let page = Page::new(expect_context::<AdminChanges>(), asked);
    let list = LocalResource::new(move || {
        page.track();
        api::admin::forecasts::page(page.filter.get())
    });
    // Without a chosen product, the curve of the first one.
    let shown = Memo::new(move |_| {
        let first = || list.get()?.ok()?.items.first().map(|item| item.product_id);
        page.picked.get().or_else(first)
    });

    view! {
        <div class="admin-page">
            <Job page=page list=list />
            <DemandChart page=page shown=shown />
            <section class="forecast-list" aria-labelledby="forecast-list-title">
                <header>
                    <h2 id="forecast-list-title">"Produits à surveiller"</h2>
                    <Filters page=page />
                </header>
                {results(page, list, shown)}
            </section>
        </div>
    }
}

fn results(page: Page, list: Remote<ForecastList>, shown: Memo<Option<i64>>) -> impl IntoView {
    move || {
        match list.get() {
        None => view! { <p class="card-note">"Chargement des prévisions…"</p> }.into_any(),
        Some(Err(_)) => {
            view! { <p class="card-note" role="alert">"Prévisions indisponibles."</p> }.into_any()
        }
        Some(Ok(list)) if list.total == 0 => {
            view! {
                <p class="card card-note">
                    "Aucune prévision à venir pour ces produits. Relancez les prévisions si elles sont dépassées."
                </p>
            }
                .into_any()
        }
        Some(Ok(list)) => {
            let days = list.forecast_days();
            let current = page.filter.get_untracked().page;
            let count = list.items.len();
            view! {
                <ForecastTable page=page items=list.items days=days shown=shown />
                <Pager
                    current=current
                    size=PAGE_SIZE
                    shown=count
                    total=list.total
                    label="Pages de produits"
                    on_go=move |to| page.filter.update(|filter| filter.page = to)
                />
            }
                .into_any()
        }
    }
    }
}
