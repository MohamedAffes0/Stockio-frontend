//! The rows of the chosen tab: deliveries, or orders to assign.

use leptos::prelude::*;

use super::{Page, table::DeliveryTable, waiting::WaitingTable};
use crate::{
    api::{self, ApiError},
    components::ui::page_numbers::PageNumbers,
    data::admin::{
        deliveries::{DeliveryPage, PAGE_SIZE, Tab},
        orders::OrderPage,
    },
};

#[derive(Clone)]
enum Rows {
    Deliveries(DeliveryPage),
    Orders(OrderPage),
}

async fn read(tab: Tab, number: i64) -> Result<Rows, ApiError> {
    match tab {
        Tab::ToAssign => api::admin::deliveries::waiting(number, PAGE_SIZE)
            .await
            .map(Rows::Orders),
        _ => api::admin::deliveries::page(tab, number)
            .await
            .map(Rows::Deliveries),
    }
}

#[component]
pub fn List(page: Page) -> impl IntoView {
    // The page, and the tab it was chosen in: another tab starts over.
    let number = RwSignal::new((Tab::default(), 0));
    Effect::watch(
        move || page.tab.get(),
        move |tab, _, _| number.set((*tab, 0)),
        false,
    );
    let shown = Memo::new(move |_| {
        let tab = page.tab.get();
        let (of, number) = number.get();
        (tab, if of == tab { number } else { 0 })
    });
    let rows = LocalResource::new(move || {
        page.track();
        let (tab, number) = shown.get();
        read(tab, number)
    });
    let go = Callback::new(move |to| number.set((page.tab.get_untracked(), to)));

    move || {
        let (tab, current) = shown.get_untracked();
        let (count, total, table) = match rows.get() {
            None => return view! { <p class="card-note">"Chargement…"</p> }.into_any(),
            Some(Err(_)) => {
                return view! { <p class="card-note" role="alert">"Liste indisponible."</p> }
                    .into_any();
            }
            Some(Ok(Rows::Deliveries(list))) => (
                list.items.len(),
                list.total,
                view! { <DeliveryTable items=list.items /> }.into_any(),
            ),
            Some(Ok(Rows::Orders(list))) => (
                list.items.len(),
                list.total,
                view! { <WaitingTable page=page items=list.items /> }.into_any(),
            ),
        };
        if total == 0 {
            return view! { <p class="card card-note">{tab.empty()}</p> }.into_any();
        }
        let unit = if tab == Tab::ToAssign {
            "commandes"
        } else {
            "livraisons"
        };
        view! {
            {table}
            <PageNumbers
                current=current
                size=PAGE_SIZE
                shown=count
                total=total
                unit=unit
                on_go=go
            />
        }
        .into_any()
    }
}
