//! The forecast demand of the next days, in three figures and a line.

use leptos::prelude::*;

use super::super::state::Sheet;
use crate::{
    api::Remote,
    components::ui::icon::Icon,
    data::admin::forecast::{DailyForecast, Stocked},
    format::order_number,
};

/// Points of the line in a box of 100 by 30, a null demand at the bottom.
fn line(daily: &[f64]) -> String {
    let highest = daily.iter().copied().fold(0.0, f64::max).max(f64::EPSILON);
    let step = 100.0 / daily.len().saturating_sub(1).max(1) as f64;
    daily
        .iter()
        .enumerate()
        .map(|(at, demand)| {
            format!(
                "{:.1},{:.1}",
                at as f64 * step,
                29.0 - demand * 28.0 / highest
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `20 u./j`, with a decimal under ten.
fn per_day(mean: f64) -> String {
    if mean >= 10.0 {
        format!("{} u./j", mean.round())
    } else {
        format!("{} u./j", format!("{mean:.1}").replace('.', ","))
    }
}

#[component]
pub fn DemandCard(
    sheet: Sheet,
    id: i64,
    forecast: Remote<(Stocked, Vec<DailyForecast>)>,
) -> impl IntoView {
    let figures = move || {
        let daily = match forecast.get() {
            None => return view! { <p class="sheet-note">"Chargement…"</p> }.into_any(),
            Some(Err(_)) => {
                return view! { <p class="sheet-note">"Prévision indisponible."</p> }.into_any();
            }
            Some(Ok((_, daily))) => daily,
        };
        if daily.is_empty() {
            return view! { <p class="sheet-note">"Aucune prévision pour ce produit."</p> }
                .into_any();
        }
        let demand: Vec<f64> = daily.iter().map(|day| day.predicted_qty).collect();
        let total: f64 = demand.iter().sum();
        let mean = total / demand.len() as f64;
        // From the current stock, as the backend computes it.
        let stock = sheet.saved.get().map_or(0, |p| p.stock_quantity);
        let cover = if mean > 0.0 {
            format!("{} j", (f64::from(stock) / mean).floor())
        } else {
            "—".to_owned()
        };
        let days = demand.len();

        view! {
            <p class="sheet-note">{days} " prochains jours"</p>
            <ul class="demand-figures">
                <li>
                    <strong>{order_number(total.round() as i64)} " u."</strong>
                    "prévues"
                </li>
                <li>
                    <strong>{per_day(mean)}</strong>
                    "en moyenne"
                </li>
                <li>
                    <strong>{cover}</strong>
                    "de couverture"
                </li>
            </ul>
            // The figures above say what the line shows.
            <svg
                class="demand-line"
                viewBox="0 0 100 30"
                preserveAspectRatio="none"
                aria-hidden="true"
            >
                <polyline points=line(&demand) />
            </svg>
        }
        .into_any()
    };

    view! {
        <section class="card sheet-card" aria-labelledby="sheet-demand">
            <h2 id="sheet-demand" class="demand-title">
                <Icon name="sparkle" />
                "Prévision de la demande"
            </h2>
            {figures}
            <a class="demand-more" href=format!("/admin/previsions?produit={id}")>
                "Voir la courbe"
            </a>
        </section>
    }
}
