use leptos::prelude::*;

use crate::format;

#[component]
pub fn PromoBadge(#[prop(into)] percent: String) -> impl IntoView {
    view! { <span class="promo-badge">"−" {format::percent(&percent)}</span> }
}
