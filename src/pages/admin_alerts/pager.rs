//! Place of the page in the list, and the buttons around it.

use leptos::prelude::*;

use super::state::Page;
use crate::{data::alert_filter::PAGE_SIZE, format::order_number};

#[component]
pub fn Pager(page: Page, shown: usize, total: i64) -> impl IntoView {
    let current = page.filter.get_untracked().page;
    let start = current * PAGE_SIZE;
    let end = start + shown as i64;
    let go = move |to: i64| {
        page.filter.update(|filter| filter.page = to);
        page.picked.set(None);
        page.notice.set(None);
    };
    let place = if shown == 0 {
        format!("Page vide sur {}", order_number(total))
    } else {
        format!(
            "{}–{} sur {}",
            order_number(start + 1),
            order_number(end),
            order_number(total)
        )
    };

    view! {
        <nav class="alert-pager" aria-label="Pages d'alertes">
            <p>{place}</p>
            <button
                type="button"
                class="button button-outline"
                disabled={current == 0}
                on:click=move |_| go(current - 1)
            >
                "Précédent"
            </button>
            <button
                type="button"
                class="button button-outline"
                disabled={end >= total}
                on:click=move |_| go(current + 1)
            >
                "Suivant"
            </button>
        </nav>
    }
}
