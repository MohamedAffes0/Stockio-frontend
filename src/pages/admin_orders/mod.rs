//! `/admin/commandes`: the orders of the shop, most recent first.

mod filters;
mod row;
mod table;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use self::{filters::Filters, table::OrderTable};
use super::admin_gate::AdminGate;
use crate::{
    api::{self, Remote},
    components::ui::page_numbers::PageNumbers,
    data::{
        admin::{
            orders::{self, Counts, OrderPage, PAGE_SIZE, Status},
            period::Choice,
        },
        day::Day,
    },
    format,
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
    // `?filtre=en-attente`, as the dashboard links to it.
    let query = use_query_map();
    let status = Memo::new(move |_| {
        query.with(|query| {
            query
                .get("filtre")
                .and_then(|slug| Status::from_slug(&slug))
        })
    });
    // The page, and the status it was chosen in: another status starts over.
    let page = RwSignal::new((None, 0));
    // Forgets the page left, so that coming back to a status starts over too.
    Effect::watch(
        move || status.get(),
        move |status, _, _| page.set((*status, 0)),
        false,
    );
    let shown = Memo::new(move |_| {
        let status = status.get();
        let (of, page) = page.get();
        (status, if of == status { page } else { 0 })
    });
    let list = LocalResource::new(move || {
        let (status, page) = shown.get();
        api::admin::orders::page(status, page)
    });
    let counts = LocalResource::new(api::admin::orders::counts);
    let today = Day::today();
    let month =
        LocalResource::new(move || api::admin::stats::overview(Choice::Month.period(today)));
    let summary = move || {
        let (_, number, _) = today.parts();
        orders::summary(
            month
                .get()
                .and_then(Result::ok)
                .map(|month| month.orders.total),
            format::month_name(number),
            counts
                .get()
                .and_then(Result::ok)
                .map(|counts| counts.pending),
        )
    };
    let go = Callback::new(move |number| page.set((status.get_untracked(), number)));

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Commandes"</h1>
                    <p class="admin-page-summary">{summary}</p>
                </div>
            </header>
            <Filters status=status counts=counts />
            {results(shown, list, counts, go)}
        </div>
    }
}

fn results(
    shown: Memo<(Option<Status>, i64)>,
    list: Remote<OrderPage>,
    counts: Remote<Counts>,
    go: Callback<i64>,
) -> impl IntoView {
    move || match list.get() {
        None => view! { <p class="card-note">"Chargement des commandes…"</p> }.into_any(),
        Some(Err(_)) => {
            view! { <p class="card-note" role="alert">"Commandes indisponibles."</p> }.into_any()
        }
        Some(Ok(list)) if list.total == 0 => {
            // Without any order at all, the filter is not the reason.
            let empty = counts
                .get_untracked()
                .and_then(Result::ok)
                .is_some_and(|counts| counts.all == 0);
            let text = if empty {
                "Aucune commande pour le moment."
            } else {
                "Aucune commande avec ce statut."
            };
            view! { <p class="card card-note">{text}</p> }.into_any()
        }
        Some(Ok(list)) => {
            let current = shown.get_untracked().1;
            let count = list.items.len();
            view! {
                <OrderTable items=list.items />
                <PageNumbers
                    current=current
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
