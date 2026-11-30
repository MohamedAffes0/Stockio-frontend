//! The chosen alert: what it is about and what can be done.

use leptos::prelude::*;

use super::{actions::Resolve, labels, state::Page, stock_order::StockOrder};
use crate::{
    components::ui::icon::Icon,
    data::admin::alert::{Alert, DeliverySubject, ProductSubject},
    format,
};

#[component]
pub fn Detail(page: Page, alert: Alert) -> impl IntoView {
    let (kind, model) = labels::kind(&alert.alert_type);
    let forecast = match alert.alert_type.as_str() {
        "stockout_risk" => "Rupture prévue",
        "delivery_delay_risk" => "Retard prévu",
        _ => kind,
    };
    let open = alert.resolved_at.is_none();
    let severity = format!("severity severity-{}", alert.severity);
    let subject = labels::subject(&alert);
    let details = labels::details(&alert);
    let id = alert.id;
    let product_id = alert.entity_id;

    view! {
        <header class="alert-detail-head">
            <p>
                <span class=severity>{labels::severity(&alert.severity)}</span>
                <span>{forecast} " · " {model}</span>
            </p>
            <button type="button" aria-label="Fermer" on:click=move |_| page.picked.set(None)>
                <Icon name="x" />
            </button>
        </header>
        <h2>{subject}</h2>
        <p class="card-note">{details}</p>
        {alert.product.as_ref().map(product_figures)}
        {alert.delivery.as_ref().map(delivery_figures)}
        <p class="alert-detail-message">{alert.message}</p>
        {(open && alert.alert_type == "stockout_risk")
            .then(|| {
                alert
                    .product
                    .clone()
                    .map(|product| {
                        view! { <StockOrder page=page product_id=product_id product=product /> }
                    })
            })}
        {open.then(|| view! { <Resolve page=page id=id /> })}
        {(!open).then(|| view! { <p class="card-note">"Alerte résolue."</p> })}
        {alert
            .product
            .map(|_| {
                view! {
                    <a class="alert-link" href=format!("/admin/previsions?produit={product_id}")>
                        "Voir la prévision du produit"
                    </a>
                }
            })}
        {alert
            .delivery
            .map(|_| {
                view! {
                    <a class="alert-link" href="/admin/livraisons">
                        "Voir les livraisons"
                    </a>
                }
            })}
    }
}

fn figure(value: String, name: &'static str) -> impl IntoView {
    view! {
        <div>
            <dt>{name}</dt>
            <dd>{value}</dd>
        </div>
    }
}

fn product_figures(product: &ProductSubject) -> impl IntoView + use<> {
    let demand = product.mean_daily.map_or_else(
        || "—".to_owned(),
        |mean| format!("{} u./j", labels::quantity(mean)),
    );
    let cover = product.cover_days.map_or_else(
        || "—".to_owned(),
        |days| format!("{} j", labels::quantity(days)),
    );

    view! {
        <dl class="alert-figures">
            {figure(format!("{} u.", product.stock_quantity), "en stock")}
            {figure(demand, "demande prévue")} {figure(cover, "de couverture")}
            {figure(format!("{} j", product.supplier_lead_days), "délai fournisseur")}
        </dl>
    }
}

fn delivery_figures(delivery: &DeliverySubject) -> impl IntoView + use<> {
    let promised = delivery
        .promised_at
        .as_deref()
        .and_then(format::short_day)
        .unwrap_or_else(|| "—".to_owned());
    let distance = delivery.distance_km.map_or_else(
        || "—".to_owned(),
        |km| format!("{} km", labels::quantity(km)),
    );

    view! {
        <dl class="alert-figures">
            {figure(labels::delivery_status(&delivery.status).to_owned(), "état")}
            {figure(promised, "date promise")} {figure(distance, "distance")}
        </dl>
    }
}
