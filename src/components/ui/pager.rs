//! Place of a page in a list, and the buttons around it.

use leptos::prelude::*;

use crate::format::order_number;

#[component]
pub fn Pager(
    /// From 0.
    current: i64,
    size: i64,
    shown: usize,
    total: i64,
    /// Name of the navigation for screen readers.
    label: &'static str,
    #[prop(into)] on_go: Callback<i64>,
) -> impl IntoView {
    let start = current * size;
    let end = start + shown as i64;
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
        <nav class="pager" aria-label=label>
            <p>{place}</p>
            <button
                type="button"
                class="button button-outline"
                disabled={current == 0}
                on:click=move |_| on_go.run(current - 1)
            >
                "Précédent"
            </button>
            <button
                type="button"
                class="button button-outline"
                disabled={end >= total}
                on:click=move |_| on_go.run(current + 1)
            >
                "Suivant"
            </button>
        </nav>
    }
}
