use leptos::prelude::*;

use crate::components::ui::icon::Icon;

/// Icon, title and text of each promise.
const PROMISES: [(&str, &str, &str); 2] = [
    (
        "banknote",
        "Paiement à la livraison",
        "En espèces, à la réception du colis.",
    ),
    (
        "package",
        "Suivi de livraison",
        "Suivez votre colis étape par étape.",
    ),
];

#[component]
pub fn TrustSection() -> impl IntoView {
    view! {
        <section class="container section" aria-label="Nos engagements">
            <ul class="trust-list">
                {PROMISES
                    .map(|(icon, title, text)| {
                        view! {
                            <li>
                                <span class="trust-icon">
                                    <Icon name=icon />
                                </span>
                                <div>
                                    <h3>{title}</h3>
                                    <p>{text}</p>
                                </div>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}
