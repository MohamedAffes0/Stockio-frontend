use leptos::prelude::*;

use crate::components::ui::button_link::{ButtonLink, ButtonStyle};

/// Shown for the links whose page is not built yet.
#[component]
pub fn ComingSoonPage() -> impl IntoView {
    view! {
        <section class="container coming-soon">
            <h1>"Bientôt disponible"</h1>
            <p>"Cette page n'est pas encore prête."</p>
            <ButtonLink href="/" style=ButtonStyle::Primary>
                "Retour à l'accueil"
            </ButtonLink>
        </section>
    }
}
