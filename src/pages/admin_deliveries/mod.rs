//! `/admin/livraisons`: the deliveries by tab.

mod list;
mod table;
mod tabs;
mod waiting;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use self::{list::List, tabs::Tabs};
use super::admin_gate::AdminGate;
use crate::{api, components::ui::icon::Icon, data::admin::deliveries::Tab, format::order_number};

/// What the parts of the page share.
#[derive(Clone, Copy)]
pub struct Page {
    /// `?onglet=`
    pub tab: Memo<Tab>,
}

impl Page {
    fn new() -> Self {
        let query = use_query_map();
        let tab = Memo::new(move |_| {
            query
                .with(|query| Tab::from_slug(&query.get("onglet")?))
                .unwrap_or_default()
        });
        Self { tab }
    }
}

#[component]
pub fn AdminDeliveriesPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Deliveries />
        </AdminGate>
    }
}

#[component]
fn Deliveries() -> impl IntoView {
    let page = Page::new();
    let counts = LocalResource::new(api::admin::deliveries::counts);
    let summary = move || {
        counts
            .get()
            .and_then(Result::ok)
            .map(|counts| format!("{} en cours", order_number(counts.in_progress)))
    };

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Livraisons"</h1>
                    <p class="admin-page-summary">{summary}</p>
                </div>
            </header>
            <Tabs page=page counts=counts />
            <div class="delivery-main">
                <List page=page />
                <p class="delivery-hint">
                    <Icon name="sparkle" />
                    "Le modèle M4 crée une alerte, avec ses 3 principaux facteurs, quand une \
                     livraison risque d'être en retard."
                </p>
            </div>
        </div>
    }
}
