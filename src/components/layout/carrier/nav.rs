//! Navigation of a carrier: a tab bar at the bottom of small screens, the same
//! tabs in the top bar of wide ones. The logout stays in the top bar.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::{
    components::{layout::logo::Logo, ui::icon::Icon},
    data::session::Session,
};

/// Label, route and icon of each tab.
const TABS: [(&str, &str, &str); 3] = [
    ("Tournée", "/livreur", "package"),
    ("Historique", "/livreur/historique", "clock"),
    ("Profil", "/livreur/profil", "user"),
];

fn tabs() -> impl IntoView {
    TABS.map(|(label, href, icon)| {
        view! {
            <A href=href exact=true>
                <Icon name=icon />
                <span>{label}</span>
            </A>
        }
    })
    .collect_view()
}

#[component]
pub fn CarrierNav() -> impl IntoView {
    let session = expect_context::<Session>();

    view! {
        <header class="carrier-bar">
            <Logo />
            <nav class="carrier-links" aria-label="Espace livreur">{tabs()}</nav>
            <button
                type="button"
                aria-label="Se déconnecter"
                title="Se déconnecter"
                on:click=move |_| session.close()
            >
                <Icon name="log-out" />
            </button>
        </header>
        <nav class="carrier-tabs" aria-label="Espace livreur">
            {tabs()}
        </nav>
    }
}
