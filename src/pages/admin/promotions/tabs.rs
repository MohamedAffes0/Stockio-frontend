//! One link per tab, with how many it has.

use leptos::prelude::*;

use super::Page;
use crate::{
    api::Remote,
    data::admin::promotions::{PromotionCounts, Tab},
    format::order_number,
};

#[component]
pub fn Tabs(page: Page, counts: Remote<PromotionCounts>) -> impl IntoView {
    view! {
        <nav class="admin-tabs" aria-label="Promotions affichées">
            {Tab::ALL
                .map(|tab| {
                    let count = move || {
                        let counts = counts.get()?.ok()?;
                        Some(order_number(tab.count(&counts)))
                    };
                    view! {
                        <a
                            href=tab.address()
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
