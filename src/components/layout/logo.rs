use leptos::prelude::*;

#[component]
pub fn Logo() -> impl IntoView {
    view! {
        <a class="logo" href="/" aria-label="Stockio, accueil">
            <span class="logo-name">"Stock" <em>"io"</em></span>
            <span class="logo-tag">"SmartWarehouse"</span>
        </a>
    }
}
