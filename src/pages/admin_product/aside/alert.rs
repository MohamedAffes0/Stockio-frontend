//! The open alert about the product, if there is one.

use leptos::prelude::*;

use super::super::state::Sheet;
use crate::{
    api::{self, Remote},
    components::ui::icon::Icon,
    data::{
        admin::{
            alert::Alert,
            forecast::{DailyForecast, Stocked, runout},
        },
        day::Day,
    },
    format::{self, order_number},
};

/// Day the forecast demand empties the stock: `"2 décembre"`.
fn runout_day(stock: i32, daily: &[DailyForecast]) -> Option<String> {
    let demand: Vec<f64> = daily.iter().map(|day| day.predicted_qty).collect();
    let day = &daily[runout(stock, &demand)?].target_date;
    Day::parse(day).map(|_| format::day_month(day))
}

/// A stockout alert stays open until the next computation, even once the stock
/// lasts the supplier delay again.
fn outdated(alert: &Alert) -> bool {
    alert.alert_type == "stockout_risk"
        && alert
            .product
            .as_ref()
            .is_some_and(|product| product.suggested_quantity.is_none())
}

fn title(alert: &Alert, stock: i32, runout: Option<String>) -> String {
    match alert.alert_type.as_str() {
        _ if stock == 0 => "Produit en rupture".to_owned(),
        _ if outdated(alert) => "Alerte de rupture encore ouverte".to_owned(),
        "stockout_risk" => runout.map_or_else(
            || "Risque de rupture".to_owned(),
            |day| format!("Rupture prévue le {day}"),
        ),
        "overstock" => "Surstock".to_owned(),
        _ => "Alerte".to_owned(),
    }
}

fn detail(alert: &Alert) -> String {
    if outdated(alert) {
        return "Le stock couvre de nouveau le délai fournisseur.".to_owned();
    }
    let severity = match alert.severity.as_str() {
        "critical" => "Alerte critique.",
        "warning" => "Alerte à surveiller.",
        _ => "Information.",
    };
    match alert.product.as_ref().and_then(|p| p.suggested_quantity) {
        Some(units) => format!(
            "{severity} Quantité conseillée : {} u.",
            order_number(units)
        ),
        None => severity.to_owned(),
    }
}

#[component]
pub fn AlertCard(
    sheet: Sheet,
    id: i64,
    forecast: Remote<(Stocked, Vec<DailyForecast>)>,
) -> impl IntoView {
    let stock = Memo::new(move |_| sheet.saved.get().map_or(0, |p| p.stock_quantity));
    // Read again with the stock: the suggested quantity depends on it.
    let alert = LocalResource::new(move || {
        stock.track();
        api::admin::product_sheet::alert(id)
    });

    move || {
        let alert = alert.get()?.ok()??;
        let day = forecast
            .get()
            .and_then(Result::ok)
            .and_then(|(_, daily)| runout_day(stock.get(), &daily));
        Some(view! {
            <a
                class="sheet-alert"
                class:critical=alert.severity == "critical"
                href="/admin/alertes"
            >
                <strong>
                    <Icon name="clock" />
                    {title(&alert, stock.get(), day)}
                </strong>
                <span>{detail(&alert)}</span>
            </a>
        })
    }
}
