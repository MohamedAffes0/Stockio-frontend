//! One link per tab, with how many it has.

use leptos::prelude::*;

use super::Page;
use crate::{
    api::Remote,
    data::admin::deliveries::{DeliveryCounts, Tab},
    format::order_number,
};

#[component]
pub fn Tabs(page: Page, counts: Remote<DeliveryCounts>) -> impl IntoView {
    view! {
        <nav class="admin-tabs" aria-label="Livraisons affichées">
            {Tab::ALL
                .map(|tab| {
                    let count = move || {
                        let counts = counts.get()?.ok()?;
                        Some(order_number(tab.count(&counts)))
                    };
                    view! {
                        <a
                            href=tab.address(None)
                            aria-current=move || (page.tab.get() == tab).then_some("page")
                        >
                            {tab.name()}
                            " "
                            <span>{count}</span>
                        </a>
                    }
                })}
        </nav>
    }
}
