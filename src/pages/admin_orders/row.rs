//! One order: who placed it, what it costs and where it stands.

use leptos::prelude::*;

use crate::{
    data::admin::orders::{self, AdminOrder, Status},
    format::{self, order_number},
};

#[component]
pub fn OrderRow(order: AdminOrder) -> impl IntoView {
    // The column heading says the currency.
    let total = format::price(&order.total).replace(" TND", "");
    let method = order
        .payment_method
        .as_deref()
        .map(|method| orders::payment_method(method).to_owned());
    let payment = order.payment_status.as_deref().map(|status| {
        let (name, class) = orders::payment_status(status);
        let name = name.to_owned();
        view! { <small class=class>{name}</small> }
    });
    let (status, status_class) = match Status::from_value(&order.status) {
        Some(status) => (
            status.name().to_owned(),
            format!("admin-orders-status {}", status.value()),
        ),
        None => (order.status.clone(), "admin-orders-status".to_owned()),
    };

    view! {
        <tr>
            <td class="admin-orders-ident">
                <a href=format!("/admin/commandes/{}", order.id)>
                    <strong>"n° " {order_number(order.id)}</strong>
                </a>
                <small>{orders::moment(&order.ordered_at)}</small>
            </td>
            <td class="admin-orders-client">
                <span>{order.client_name}</span>
                <small>{order.governorate}</small>
            </td>
            <td class="admin-orders-number" data-name="Articles">
                {order.item_count}
            </td>
            <td class="admin-orders-number" data-name="Total (TND)">
                {total}
            </td>
            <td class="admin-orders-payment" data-name="Paiement">
                <span>{method}</span>
                {payment}
            </td>
            <td class="admin-orders-state">
                <span class=status_class>{status}</span>
            </td>
        </tr>
    }
}
