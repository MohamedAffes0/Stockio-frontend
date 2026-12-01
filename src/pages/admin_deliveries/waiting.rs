//! The confirmed orders without a carrier; one is chosen for the panel.

use leptos::prelude::*;

use super::Page;
use crate::{
    data::admin::{
        deliveries::Tab,
        orders::{self, AdminOrder},
    },
    format::{self, order_number},
};

fn row(page: Page, order: AdminOrder) -> impl IntoView {
    let id = order.id;
    let chosen = move || page.order.get() == Some(id);

    view! {
        <tr class:selected=chosen>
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
            <td class="delivery-state">
                <a
                    class="button button-outline"
                    href=Tab::ToAssign.address(Some(id))
                    aria-current=move || chosen().then_some("true")
                >
                    "Affecter"
                </a>
            </td>
        </tr>
    }
}

#[component]
pub fn WaitingTable(page: Page, items: Vec<AdminOrder>) -> impl IntoView {
    view! {
        <table class="delivery-table">
            <thead>
                <tr>
                    <th scope="col">"Commande"</th>
                    <th scope="col">"Client et destination"</th>
                    <th scope="col">"Passée"</th>
                    <th scope="col">"Articles"</th>
                    <th scope="col">"Total"</th>
                    <th scope="col">
                        <span class="visually-hidden">"Action"</span>
                    </th>
                </tr>
            </thead>
            <tbody>{items.into_iter().map(|order| row(page, order)).collect_view()}</tbody>
        </table>
    }
}
