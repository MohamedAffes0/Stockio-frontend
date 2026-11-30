//! Entries of the administration menu, by section, with what waits in them.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::{
    api,
    components::ui::icon::Icon,
    data::{admin::changes::AdminChanges, models::CurrentState},
};

/// Number shown beside an entry.
#[derive(Clone, Copy)]
enum Count {
    None,
    Alerts,
    Orders,
    Deliveries,
}

/// Label, route, icon and count.
type Entry = (&'static str, &'static str, &'static str, Count);

const SECTIONS: [(&str, &[Entry]); 5] = [
    (
        "Pilotage",
        &[
            ("Tableau de bord", "/admin", "house", Count::None),
            ("Alertes", "/admin/alertes", "clock", Count::Alerts),
            ("Prévisions", "/admin/previsions", "sparkle", Count::None),
            ("Ciblage coupons", "/admin/ciblage", "sparkle", Count::None),
        ],
    ),
    (
        "Catalogue",
        &[
            ("Produits", "/admin/produits", "layout-grid", Count::None),
            (
                "Catégories",
                "/admin/categories",
                "layout-grid",
                Count::None,
            ),
            (
                "Promotions",
                "/admin/promotions",
                "credit-card",
                Count::None,
            ),
        ],
    ),
    (
        "Ventes",
        &[
            ("Commandes", "/admin/commandes", "package", Count::Orders),
            ("Coupons", "/admin/coupons", "banknote", Count::None),
        ],
    ),
    (
        "Logistique",
        &[
            (
                "Livraisons",
                "/admin/livraisons",
                "truck",
                Count::Deliveries,
            ),
            ("Livreurs", "/admin/livreurs", "user", Count::None),
        ],
    ),
    (
        "Comptes",
        &[("Utilisateurs", "/admin/utilisateurs", "user", Count::None)],
    ),
];

fn value(count: Count, state: &CurrentState) -> Option<i64> {
    let value = match count {
        Count::None => return None,
        Count::Alerts => state.open_stock_alerts + state.open_delay_alerts,
        Count::Orders => state.pending_orders,
        Count::Deliveries => state.deliveries_in_progress,
    };
    (value > 0).then_some(value)
}

#[component]
pub fn Menu() -> impl IntoView {
    // The menu stays usable without the counts.
    let changes = expect_context::<AdminChanges>();
    let state = LocalResource::new(move || {
        changes.track();
        api::admin::stats::current_state()
    });

    view! {
        {SECTIONS
            .map(|(section, entries)| {
                view! {
                    <p class="admin-section eyebrow">{section}</p>
                    <ul>
                        {entries
                            .iter()
                            .map(|&(label, href, icon, count)| {
                                let badge = move || {
                                    let state = state.get()?.ok()?;
                                    value(count, &state)
                                };
                                view! {
                                    <li>
                                        // The dashboard is the start of every other address.
                                        <A href=href exact={href == "/admin"}>
                                            <Icon name=icon />
                                            <span>{label}</span>
                                            {move || {
                                                badge()
                                                    .map(|number| {
                                                        view! {
                                                            <span
                                                                class="admin-count"
                                                                class:admin-count-alert=matches!(count, Count::Alerts)
                                                            >
                                                                {number}
                                                            </span>
                                                        }
                                                    })
                                            }}
                                        </A>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }
            })
            .collect_view()}
    }
}
