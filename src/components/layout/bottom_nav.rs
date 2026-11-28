use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::ui::icon::Icon;

/// Label, route and icon of each tab.
const TABS: [(&str, &str, &str); 5] = [
    ("Accueil", "/", "house"),
    ("Catalogue", "/catalogue", "layout-grid"),
    ("Panier", "/panier", "shopping-bag"),
    ("Commandes", "/commandes", "package"),
    ("Compte", "/compte", "user"),
];

/// Main navigation of small screens.
#[component]
pub fn BottomNav() -> impl IntoView {
    view! {
        <nav class="bottom-nav" aria-label="Navigation principale">
            {TABS
                .map(|(label, href, icon)| {
                    view! {
                        <A href=href exact=true>
                            <Icon name=icon />
                            <span>{label}</span>
                        </A>
                    }
                })
                .collect_view()}
        </nav>
    }
}
