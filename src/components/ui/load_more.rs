//! Progress through a list read a page at a time, and the button that extends it.

use leptos::prelude::*;

use crate::format;

#[component]
pub fn LoadMore(
    #[prop(into)] shown: Signal<u64>,
    #[prop(into)] total: Signal<u64>,
    #[prop(into)] loading: Signal<bool>,
    #[prop(into)] on_more: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="load-more">
            <p>{move || format!("Vous avez vu {} sur {}", format::products(shown.get()), total.get())}</p>
            <progress value=shown max=total aria-hidden="true"></progress>
            <Show when=move || { shown.get() < total.get() }>
                <button
                    type="button"
                    class="button button-outline"
                    disabled=loading
                    on:click=move |_| on_more.run(())
                >
                    "Afficher plus de produits"
                </button>
            </Show>
        </div>
    }
}
