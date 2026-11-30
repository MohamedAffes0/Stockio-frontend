//! One link per status, with how many orders it has.

use leptos::prelude::*;

use crate::{
    api::Remote,
    data::admin::orders::{Counts, Status},
    format::order_number,
};

#[component]
pub fn Filters(status: Memo<Option<Status>>, counts: Remote<Counts>) -> impl IntoView {
    view! {
        <nav class="admin-tabs" aria-label="Statut des commandes">
            {link(status, counts, None)}
            {Status::ALL.map(|filter| link(status, counts, Some(filter)))}
        </nav>
    }
}

fn link(
    status: Memo<Option<Status>>,
    counts: Remote<Counts>,
    filter: Option<Status>,
) -> impl IntoView {
    let href = match filter {
        Some(filter) => format!("/admin/commandes?filtre={}", filter.slug()),
        None => "/admin/commandes".to_owned(),
    };
    let count = move || {
        let counts = counts.get()?.ok()?;
        let count = filter.map_or(counts.all, |filter| filter.count(&counts));
        Some(order_number(count))
    };

    view! {
        <a href=href aria-current=move || (status.get() == filter).then_some("page")>
            {filter.map_or("Toutes", Status::filter_name)}
            " "
            <span>{count}</span>
        </a>
    }
}
