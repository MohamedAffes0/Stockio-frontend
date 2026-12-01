//! The confirmed orders without a carrier.

use leptos::prelude::*;

use crate::{
    data::admin::orders::{self, AdminOrder},
    format::{self, order_number},
};

fn row(order: AdminOrder) -> impl IntoView {
    let id = order.id;

    view! {
        <tr>
            <td class="delivery-ident">
                <strong>"n° " {order_number(id)}</strong>
                <a href=format!("/admin/commandes/{id}")>"Voir la commande"</a>
            </td>
            <td class="delivery-client">
                <strong>{order.client_name}</strong>
                <small>{order.governorate}</small>
            </td>
            <td data-name="Passée">{orders::moment(&order.ordered_at)}</td>
            <td data-name="Articles">{order.item_count}</td>
            <td data-name="Total">{format::price(&order.total)}</td>
        </tr>
    }
}

#[component]
pub fn WaitingTable(items: Vec<AdminOrder>) -> impl IntoView {
    view! {
        <table class="delivery-table">
            <thead>
                <tr>
                    <th scope="col">"Commande"</th>
                    <th scope="col">"Client et destination"</th>
                    <th scope="col">"Passée"</th>
                    <th scope="col">"Articles"</th>
                    <th scope="col">"Total"</th>
                </tr>
            </thead>
            <tbody>{items.into_iter().map(row).collect_view()}</tbody>
        </table>
    }
}
