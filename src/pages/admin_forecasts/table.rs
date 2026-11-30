//! The products of the page.

use leptos::prelude::*;

use super::coverage::coverage;
use crate::{data::forecast::ProductDemand, format::order_number};

#[component]
pub fn ForecastTable(
    items: Vec<ProductDemand>,
    /// Days of the window that are forecast.
    days: i64,
) -> impl IntoView {
    let total = format!("Prévu sur {days} j");

    view! {
        <table class="forecast-table">
            <thead>
                <tr>
                    <th scope="col">"Produit"</th>
                    <th scope="col" class="forecast-number">"Stock"</th>
                    <th scope="col" class="forecast-number">"Délai fourn."</th>
                    <th scope="col" class="forecast-number">{total.clone()}</th>
                    <th scope="col" class="forecast-number">"Moyenne / jour"</th>
                    <th scope="col">"Couverture"</th>
                </tr>
            </thead>
            <tbody>
                {items
                    .into_iter()
                    .map(|item| row(item, &total))
                    .collect_view()}
            </tbody>
        </table>
    }
}

/// `20,0 u.`, with a second decimal for a demand that would read as none.
fn mean(daily: f64) -> String {
    let decimals = if daily > 0.0 && daily < 0.1 { 2 } else { 1 };
    format!("{} u.", format!("{daily:.decimals$}").replace('.', ","))
}

fn figure(name: String, value: String) -> impl IntoView {
    // The name replaces the column heading on small screens.
    view! {
        <td class="forecast-number" data-name=name>
            {value}
        </td>
    }
}

fn row(item: ProductDemand, total: &str) -> impl IntoView + use<> {
    let cover = coverage(
        item.stock_quantity,
        item.cover_days,
        item.supplier_lead_days,
    );
    let spoken = format!("Couverture {} : {}", cover.level.name(), cover.text);

    view! {
        <tr>
            <td class="forecast-product">
                <strong>{item.name}</strong>
                <span>{item.sku}</span>
            </td>
            {figure("Stock".to_owned(), format!("{} u.", order_number(item.stock_quantity.into())))}
            {figure("Délai fourn.".to_owned(), format!("{} j", item.supplier_lead_days))}
            {figure(
                total.to_owned(),
                format!("{} u.", order_number(item.predicted_total.round() as i64)),
            )}
            {figure("Moyenne / jour".to_owned(), mean(item.mean_daily))}
            <td class="forecast-cover">
                <span class=cover.level.class() title=spoken.clone()>
                    // Read instead of the bar and the number.
                    <span class="cover-bar" aria-hidden="true">
                        <span style:width=format!("{:.1}%", cover.width)></span>
                    </span>
                    <span aria-hidden="true">{cover.text}</span>
                    <span class="visually-hidden">{spoken.clone()}</span>
                </span>
            </td>
        </tr>
    }
}
