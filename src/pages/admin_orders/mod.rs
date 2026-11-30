//! `/admin/commandes`: the orders of the shop, most recent first.

mod row;
mod table;

use leptos::prelude::*;

use self::table::OrderTable;
use super::admin_gate::AdminGate;
use crate::{
    api::{self, Remote},
    components::ui::page_numbers::PageNumbers,
    data::admin::orders::{OrderPage, PAGE_SIZE},
};

#[component]
pub fn AdminOrdersPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Orders />
        </AdminGate>
    }
}

#[component]
fn Orders() -> impl IntoView {
    // From 0.
    let page = RwSignal::new(0_i64);
    let list = LocalResource::new(move || api::admin::orders::page(None, page.get()));
    let go = Callback::new(move |number| page.set(number));

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <h1>"Commandes"</h1>
            </header>
            {results(page, list, go)}
        </div>
    }
}

fn results(page: RwSignal<i64>, list: Remote<OrderPage>, go: Callback<i64>) -> impl IntoView {
    move || match list.get() {
        None => view! { <p class="card-note">"Chargement des commandes…"</p> }.into_any(),
        Some(Err(_)) => {
            view! { <p class="card-note" role="alert">"Commandes indisponibles."</p> }.into_any()
        }
        Some(Ok(list)) if list.total == 0 => {
            view! { <p class="card card-note">"Aucune commande pour le moment."</p> }.into_any()
        }
        Some(Ok(list)) => {
            let count = list.items.len();
            view! {
                <OrderTable items=list.items />
                <PageNumbers
                    current=page.get_untracked()
                    size=PAGE_SIZE
                    shown=count
                    total=list.total
                    unit="commandes"
                    on_go=go
                />
            }
            .into_any()
        }
    }
}
