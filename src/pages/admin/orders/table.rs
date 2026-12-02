//! The orders of the page.

use leptos::prelude::*;

use super::row::OrderRow;
use crate::data::admin::orders::AdminOrder;

#[component]
pub fn OrderTable(items: Vec<AdminOrder>) -> impl IntoView {
    view! {
        <table class="admin-orders">
            <thead>
                <tr>
                    <th scope="col">"Commande"</th>
                    <th scope="col">"Client"</th>
                    <th scope="col" class="admin-orders-number">"Articles"</th>
                    <th scope="col" class="admin-orders-number">"Total (TND)"</th>
                    <th scope="col">"Paiement"</th>
                    <th scope="col">"Statut"</th>
                </tr>
            </thead>
            <tbody>
                {items
                    .into_iter()
                    .map(|order| view! { <OrderRow order=order /> })
                    .collect_view()}
            </tbody>
        </table>
    }
}
