//! Pages of the carrier space, not built yet.

use leptos::prelude::*;

#[component]
fn Soon(title: &'static str) -> impl IntoView {
    view! {
        <section class="container coming-soon">
            <h1>{title}</h1>
            <p>"Cette page n'est pas encore prête."</p>
        </section>
    }
}

#[component]
pub fn CarrierTourPage() -> impl IntoView {
    view! { <Soon title="Tournée du jour" /> }
}

#[component]
pub fn CarrierHistoryPage() -> impl IntoView {
    view! { <Soon title="Historique" /> }
}

#[component]
pub fn CarrierProfilePage() -> impl IntoView {
    view! { <Soon title="Profil" /> }
}
