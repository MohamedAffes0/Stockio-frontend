//! The carriers of the page.

use leptos::prelude::*;

use crate::data::admin::carriers::{CarrierRow, Vehicle};

#[component]
pub fn CarrierTable(items: Vec<CarrierRow>) -> impl IntoView {
    view! {
        <table class="carrier-table">
            <thead>
                <tr>
                    <th scope="col">"Livreur"</th>
                    <th scope="col">"Société"</th>
                    <th scope="col">"Véhicule"</th>
                    <th scope="col">"Zone"</th>
                    <th scope="col" class="carrier-number">"En cours"</th>
                </tr>
            </thead>
            <tbody>
                {items
                    .into_iter()
                    .map(|carrier| {
                        view! {
                            <tr>
                                <td class="carrier-ident">
                                    <strong>{carrier.full_name}</strong>
                                    <span>{carrier.email}</span>
                                </td>
                                <td data-name="Société">{carrier.company_name}</td>
                                <td data-name="Véhicule">{Vehicle::name_of(&carrier.vehicle_type)}</td>
                                <td data-name="Zone">{carrier.zone.unwrap_or_else(|| "—".to_owned())}</td>
                                <td data-name="En cours" class="carrier-number">
                                    {carrier.deliveries_in_progress}
                                </td>
                            </tr>
                        }
                    })
                    .collect_view()}
            </tbody>
        </table>
    }
}
