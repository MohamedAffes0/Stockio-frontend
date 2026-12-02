//! The deliveries of the page.

use leptos::prelude::*;

use crate::{
    data::admin::deliveries::{self, DeliveryRow},
    format::order_number,
};

fn row(delivery: DeliveryRow, now: &str) -> impl IntoView + use<> {
    let (promise, promise_class) = deliveries::promise(&delivery, now);
    let destination =
        deliveries::destination(&delivery.governorate, delivery.distance_km.as_deref());
    let status = deliveries::status_name(&delivery.status).to_owned();
    let status_class = format!("delivery-status {}", delivery.status);

    view! {
        <tr>
            <td class="delivery-ident">
                <strong>"n° " {order_number(delivery.id)}</strong>
                <a href=format!(
                    "/admin/commandes/{}",
                    delivery.order_id,
                )>"cmd " {order_number(delivery.order_id)}</a>
            </td>
            <td class="delivery-client">
                <strong>{delivery.client_name}</strong>
                <small>{destination}</small>
            </td>
            <td data-name="Livreur">{delivery.carrier_company.unwrap_or_else(|| "—".to_owned())}</td>
            <td class="delivery-state">
                <span class=status_class>{status}</span>
            </td>
            <td data-name="Promise">
                <span class=promise_class>{promise}</span>
            </td>
            <td data-name="Alerte M4">
                {if delivery.delay_alert {
                    view! { <span class="delivery-status failed">"Retard probable"</span> }
                        .into_any()
                } else {
                    view! { <span>"—"</span> }.into_any()
                }}
            </td>
        </tr>
    }
}

#[component]
pub fn DeliveryTable(items: Vec<DeliveryRow>) -> impl IntoView {
    let now = String::from(js_sys::Date::new_0().to_iso_string());

    view! {
        <table class="delivery-table">
            <thead>
                <tr>
                    <th scope="col">"Livraison"</th>
                    <th scope="col">"Client et destination"</th>
                    <th scope="col">"Livreur"</th>
                    <th scope="col">"État"</th>
                    <th scope="col">"Promise"</th>
                    <th scope="col">"Alerte M4"</th>
                </tr>
            </thead>
            <tbody>{items.into_iter().map(|delivery| row(delivery, &now)).collect_view()}</tbody>
        </table>
    }
}
