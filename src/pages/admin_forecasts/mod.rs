//! `/admin/previsions`: the demand forecast by the ML service.

mod coverage;
mod filters;
mod job;
mod state;
mod table;

use leptos::prelude::*;

use self::{filters::Filters, job::Job, state::Page, table::ForecastTable};
use super::admin_gate::AdminGate;
use crate::{
    api::{self, Remote},
    components::ui::pager::Pager,
    data::forecast::{ForecastList, PAGE_SIZE},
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
    let page = Page::new();
    let list = LocalResource::new(move || api::forecasts::page(page.filter.get()));

    view! {
        <div class="admin-page">
            <Job list=list />
            <section class="forecast-list" aria-labelledby="forecast-list-title">
                <header>
                    <h2 id="forecast-list-title">"Produits à surveiller"</h2>
                    <Filters page=page />
                </header>
                {results(page, list)}
            </section>
        </div>
    }
}

fn results(page: Page, list: Remote<ForecastList>) -> impl IntoView {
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
                <ForecastTable items=list.items days=days />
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
