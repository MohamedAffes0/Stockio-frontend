use leptos::prelude::*;

use super::icon_paths::paths;

/// Decorative icon, following the text color. Give the parent a label when the
/// icon stands alone.
#[component]
pub fn Icon(#[prop(into)] name: String) -> impl IntoView {
    view! {
        <svg
            class="icon"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            inner_html=paths(&name)
        ></svg>
    }
}
