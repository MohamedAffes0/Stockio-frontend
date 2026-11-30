//! `/admin`: the dashboard, one file per block.

mod alerts;
mod chart;
mod figures;
mod forecast;
mod labels;
mod period_tabs;
mod scale;
mod statuses;
mod todo;
mod top_products;

use leptos::prelude::*;

use self::{
    alerts::Alerts, chart::SalesChart, figures::Figures, period_tabs::PeriodTabs,
    statuses::Statuses, todo::Todo, top_products::TopProducts,
};
use super::admin_gate::AdminGate;
use crate::{
    api::{self, ApiError},
    data::{
        admin::{dashboard::Overview, period::Choice, saved_period},
        day::Day,
    },
    format,
};

/// Figures of the period and of the one it is compared with.
#[derive(Clone)]
struct Compared {
    choice: Choice,
    current: Overview,
    previous: Overview,
    /// Time of the reading.
    read_at: Option<String>,
}

async fn compared(choice: Choice, today: Day) -> Result<Compared, ApiError> {
    let current = api::admin::stats::overview(choice.period(today)).await?;
    let previous = api::admin::stats::overview(choice.previous(today)).await?;
    let now = String::from(js_sys::Date::new_0().to_iso_string());
    Ok(Compared {
        choice,
        current,
        previous,
        read_at: format::time(&now),
    })
}

#[component]
pub fn DashboardPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Dashboard />
        </AdminGate>
    }
}

#[component]
fn Dashboard() -> impl IntoView {
    let now = String::from(js_sys::Date::new_0().to_iso_string());
    // Days are Tunisian, as those of the backend.
    let today = format::tunisian_iso_day(&now)
        .and_then(|day| Day::parse(&day))
        .unwrap_or_else(|| Day::new(1970, 1, 1));
    // The last period chosen is found again when coming back to the page.
    let choice = RwSignal::new(saved_period::load().unwrap_or(Choice::Month));
    Effect::new(move |_| saved_period::save(choice.get()));

    let overview = LocalResource::new(move || compared(choice.get(), today));
    let sales = LocalResource::new(move || {
        let period = choice.get().period(today);
        async move { api::admin::stats::daily_sales(period).await }
    });
    let products = LocalResource::new(move || {
        let period = choice.get().period(today);
        async move { api::admin::stats::top_products(period).await }
    });
    let read_at = move || {
        let read = overview.get()?.ok()?.read_at?;
        Some(format!(" · données à jour à {read}"))
    };

    view! {
        <div class="dashboard">
            <header class="dashboard-head">
                <div>
                    <h1>"Tableau de bord"</h1>
                    <p>{labels::long_day(today)} {read_at}</p>
                </div>
                <PeriodTabs choice=choice today=today />
            </header>
            {move || match overview.get() {
                None => view! { <p class="card-note">"Chargement des chiffres…"</p> }.into_any(),
                Some(Err(_)) => {
                    view! { <p class="card-note" role="alert">"Chiffres indisponibles."</p> }
                        .into_any()
                }
                Some(Ok(figures)) => {
                    view! {
                        <Figures figures=figures.clone() today=today />
                        <Todo state=figures.current.current />
                    }
                        .into_any()
                }
            }}
            <div class="dashboard-row dashboard-row-chart">
                <SalesChart sales=sales today=today />
                <Statuses overview=overview today=today />
            </div>
            <div class="dashboard-row">
                <TopProducts products=products />
                <Alerts overview=overview />
            </div>
        </div>
    }
}
