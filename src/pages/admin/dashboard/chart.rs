//! Sales of the period, a bar a day or a month.

use leptos::prelude::*;

use super::{
    labels,
    scale::{Bar, bars, graduation, step},
};
use crate::{
    api::Remote,
    data::{
        admin::{dashboard::DailySales, period::Period},
        day::Day,
    },
    format::{amount, grouped_amount, orders},
};

#[component]
pub fn SalesChart(sales: Remote<Vec<DailySales>>, today: Day) -> impl IntoView {
    view! {
        <section class="card chart">
            {move || match sales.get() {
                None => view! { <p class="card-note">"Chargement des ventes…"</p> }.into_any(),
                Some(Err(_)) => {
                    view! { <p class="card-note" role="alert">"Ventes indisponibles."</p> }
                        .into_any()
                }
                Some(Ok(sales)) => view! { <Plot sales=sales today=today /> }.into_any(),
            }}
        </section>
    }
}

#[component]
fn Plot(sales: Vec<DailySales>, today: Day) -> impl IntoView {
    let day_of = |sale: Option<&DailySales>| sale.and_then(|sale| Day::parse(&sale.day));
    let period = day_of(sales.first())
        .zip(day_of(sales.last()))
        .map(|(from, to)| labels::range(Period { from, to }));
    let (monthly, bars) = bars(&sales, today);
    let (title, unit) = match monthly {
        true => ("Ventes mensuelles", "mois"),
        false => ("Ventes quotidiennes", "jour"),
    };
    let unfinished = bars.iter().any(|bar| bar.unfinished);

    let highest = bars.iter().map(|bar| bar.millimes).max().unwrap_or(0);
    let step = step(highest);
    let graduations = (highest.max(1) + step - 1) / step;
    let top = graduations * step;
    // One label in so many, so that they do not touch.
    let every = match (monthly, bars.len()) {
        (true, count) => count.div_ceil(5),
        (false, count) => count.div_ceil(5).max(1),
    };
    let count = bars.len();
    let shown = RwSignal::new(None::<usize>);
    let all = StoredValue::new(bars.clone());

    view! {
        <h2>{title}</h2>
        <p class="card-subtitle">"Chiffre d'affaires par " {unit} ", en TND · " {period}</p>
        <div class="chart-body">
            <div class="chart-axis" aria-hidden="true">
                {(0..=graduations)
                    .rev()
                    .map(|n| view! { <span>{graduation(n * step)}</span> })
                    .collect_view()}
            </div>
            <div class="chart-plot" on:mouseleave=move |_| shown.set(None)>
                <div class="chart-grid" aria-hidden="true">
                    {(0..=graduations).map(|_| view! { <span></span> }).collect_view()}
                </div>
                <div class="chart-bars">
                    {bars
                        .into_iter()
                        .enumerate()
                        .map(|(index, bar)| {
                            let height = bar.millimes as f64 * 100.0 / top as f64;
                            let label = describe(&bar);
                            let tick = (index % every == 0).then(|| bar.tick.clone());
                            view! {
                                <button
                                    type="button"
                                    aria-label=label
                                    class:unfinished=bar.unfinished
                                    class:shown=move || shown.get() == Some(index)
                                    on:mouseenter=move |_| shown.set(Some(index))
                                    on:focus=move |_| shown.set(Some(index))
                                    on:blur=move |_| shown.set(None)
                                    on:click=move |_| shown.set(Some(index))
                                >
                                    <span class="chart-bar" style:height=format!("{height:.2}%")></span>
                                    <span class="chart-tick">{tick}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                {move || {
                    let index = shown.get()?;
                    let bar = all.with_value(|bars| bars.get(index).cloned())?;
                    let place = (index as f64 + 0.5) * 100.0 / count as f64;
                    Some(
                        // Shifted by as much as it is far, it stays inside the plot.
                        view! {
                            <div
                                class="chart-tooltip"
                                style=format!("left: {place:.2}%; transform: translateX(-{place:.2}%)")
                                aria-hidden="true"
                            >
                                <span>{bar.title.clone()}</span>
                                <strong>{grouped_amount(&amount(bar.millimes))} " TND"</strong>
                                <span>{orders(bar.orders.max(0) as u64)}</span>
                            </div>
                        },
                    )
                }}
            </div>
        </div>
        {unfinished
            .then(|| {
                view! {
                    <p class="chart-legend">
                        <span></span>
                        "En cours, incomplet (" {labels::short_day(today)} ")"
                    </p>
                }
            })}
    }
}

fn describe(bar: &Bar) -> String {
    format!(
        "{} : {} TND, {}",
        bar.title,
        grouped_amount(&amount(bar.millimes)),
        orders(bar.orders.max(0) as u64)
    )
}
