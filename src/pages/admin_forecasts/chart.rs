//! Demand of the chosen product day by day, and when its stock runs out.

use leptos::prelude::*;

use super::{
    curve::{labelled, step},
    state::Page,
};
use crate::{
    api,
    data::{
        admin::forecast::{DailyForecast, Stocked, runout},
        day::Day,
    },
    format::short_month,
};

/// Brought into view when a product is chosen further down.
pub const CHART_ID: &str = "forecast-curve";

#[component]
pub fn DemandChart(page: Page, shown: Memo<Option<i64>>) -> impl IntoView {
    let curve = LocalResource::new(move || {
        page.track();
        let id = shown.get();
        async move {
            match id {
                Some(id) => Some(api::admin::forecasts::curve(id).await),
                None => None,
            }
        }
    });

    view! {
        <section class="card curve" id=CHART_ID>
            {move || match curve.get() {
                None => view! { <p class="card-note">"Chargement de la courbe…"</p> }.into_any(),
                Some(None) => view! { <p class="card-note">"Aucun produit à montrer."</p> }.into_any(),
                Some(Some(Err(_))) => {
                    view! { <p class="card-note" role="alert">"Courbe indisponible."</p> }.into_any()
                }
                Some(Some(Ok((product, daily)))) => {
                    view! { <Plot product=product daily=daily /> }.into_any()
                }
            }}
        </section>
    }
}

/// `2 déc.`
fn day_name(day: &str) -> String {
    Day::parse(day).map_or_else(
        || day.to_owned(),
        |day| {
            let (_, month, date) = day.parts();
            format!("{date} {}", short_month(month))
        },
    )
}

fn units(quantity: f64) -> String {
    format!("{} u.", format!("{quantity:.1}").replace('.', ","))
}

#[component]
fn Plot(product: Stocked, daily: Vec<DailyForecast>) -> impl IntoView {
    let count = daily.len();
    if count == 0 {
        return view! {
            <h2>{product.name}</h2>
            <p class="card-note">"Aucune prévision à venir pour ce produit."</p>
        }
        .into_any();
    }
    let quantities: Vec<f64> = daily.iter().map(|day| day.predicted_qty).collect();
    let highest = quantities.iter().copied().fold(0.0, f64::max);
    let step = step(highest);
    let graduations = ((highest / step as f64).ceil() as i64).max(1);
    let top = (graduations * step) as f64;
    // Percentages of the plot, in the middle of the column of each day.
    let x = move |index: usize| (index as f64 + 0.5) * 100.0 / count as f64;
    let y = move |quantity: f64| 100.0 - quantity * 100.0 / top;
    let line = quantities
        .iter()
        .enumerate()
        .map(|(index, quantity)| format!("{:.2},{:.2}", x(index), y(*quantity)))
        .collect::<Vec<_>>()
        .join(" ");

    let end = runout(product.stock_quantity, &quantities).map(|index| {
        let text = if product.stock_quantity <= 0 {
            "Stock déjà épuisé".to_owned()
        } else {
            format!(
                "Stock épuisé vers le {}",
                day_name(&daily[index].target_date)
            )
        };
        (x(index), text)
    });
    let covered = end.is_none();
    let shown = RwSignal::new(None::<usize>);
    let all = StoredValue::new(daily.clone());

    view! {
        <h2>{product.name}</h2>
        <p class="card-subtitle">"Unités prévues par jour sur les " {count} " prochains jours"</p>
        <div class="chart-body">
            <div class="chart-axis" aria-hidden="true">
                {(0..=graduations)
                    .rev()
                    .map(|n| view! { <span>{n * step}</span> })
                    .collect_view()}
            </div>
            <div class="chart-plot" on:mouseleave=move |_| shown.set(None)>
                <div class="chart-grid" aria-hidden="true">
                    {(0..=graduations).map(|_| view! { <span></span> }).collect_view()}
                </div>
                <svg
                    class="curve-line"
                    viewBox="0 0 100 100"
                    preserveAspectRatio="none"
                    aria-hidden="true"
                >
                    <polyline points=line />
                </svg>
                {end
                    .map(|(at, text)| {
                        view! {
                            <div class="curve-end" style:left=format!("{at:.2}%")></div>
                            // Shifted by as much as it is far, it stays inside the plot.
                            <p
                                class="curve-flag"
                                style=format!("left: {at:.2}%; transform: translateX(-{at:.2}%)")
                            >
                                {text}
                            </p>
                        }
                    })}
                <div class="curve-days">
                    {daily
                        .iter()
                        .enumerate()
                        .map(|(index, day)| {
                            let name = day_name(&day.target_date);
                            let label = format!("{name} : {}", units(day.predicted_qty));
                            let tick = labelled(index, count).then_some(name);
                            let height = day.predicted_qty * 100.0 / top;
                            view! {
                                <button
                                    type="button"
                                    aria-label=label
                                    class:shown=move || shown.get() == Some(index)
                                    on:mouseenter=move |_| shown.set(Some(index))
                                    on:focus=move |_| shown.set(Some(index))
                                    on:blur=move |_| shown.set(None)
                                    on:click=move |_| shown.set(Some(index))
                                >
                                    <span class="curve-dot" style:bottom=format!("{height:.2}%")></span>
                                    <span class="chart-tick">{tick}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                {move || {
                    let index = shown.get()?;
                    let day = all.with_value(|daily| daily.get(index).cloned())?;
                    let at = x(index);
                    Some(
                        view! {
                            <div
                                class="chart-tooltip"
                                style=format!("left: {at:.2}%; transform: translateX(-{at:.2}%)")
                                aria-hidden="true"
                            >
                                <span>{day_name(&day.target_date)}</span>
                                <strong>{units(day.predicted_qty)}</strong>
                            </div>
                        },
                    )
                }}
            </div>
        </div>
        {covered
            .then(|| {
                view! {
                    <p class="card-note">"Le stock couvre toute la demande prévue sur la période."</p>
                }
            })}
    }
    .into_any()
}
