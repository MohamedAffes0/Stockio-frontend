//! `/admin/livraisons`: the deliveries by tab, and the panel giving a confirmed
//! order to a carrier.

mod carriers;
mod form;
mod list;
mod panel;
mod table;
mod tabs;
mod waiting;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use self::{list::List, panel::Panel, tabs::Tabs};
use super::admin_gate::AdminGate;
use crate::{
    api,
    components::ui::{form_notice::FormNotice, icon::Icon},
    data::{
        admin::{changes::AdminChanges, deliveries::Tab},
        saving::Saving,
    },
    format::order_number,
};

/// What the parts of the page share.
#[derive(Clone, Copy)]
pub struct Page {
    /// `?onglet=`
    pub tab: Memo<Tab>,
    /// `?commande=`, the order to assign.
    pub order: Memo<Option<i64>>,
    pub saving: Saving,
    version: RwSignal<u32>,
    menu: AdminChanges,
}

impl Page {
    fn new() -> Self {
        let query = use_query_map();
        let order =
            Memo::new(move |_| query.with(|query| query.get("commande")?.parse::<i64>().ok()));
        let tab = Memo::new(move |_| {
            query
                .with(|query| Tab::from_slug(&query.get("onglet")?))
                .unwrap_or_default()
        });
        Self {
            tab,
            order,
            saving: Saving::new(),
            version: RwSignal::new(0),
            menu: expect_context::<AdminChanges>(),
        }
    }

    /// Reads again after the next [`Page::reload`].
    pub fn track(self) {
        self.version.track();
    }

    /// Reads the lists and the counts again.
    pub fn reload(self) {
        self.version.try_update(|version| *version += 1);
        self.menu.notify();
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
    // What was said about one tab or order does not hold for another. A success
    // stays when the assigned order leaves the panel.
    Effect::watch(
        move || page.tab.get(),
        move |_, _, _| page.saving.notice.set(None),
        false,
    );
    Effect::watch(
        move || page.order.get(),
        move |_, _, _| {
            page.saving.notice.update(|notice| {
                if matches!(notice, Some(Err(_))) {
                    *notice = None;
                }
            });
        },
        false,
    );
    let counts = LocalResource::new(move || {
        page.track();
        api::admin::deliveries::counts()
    });
    let carriers = LocalResource::new(move || {
        page.track();
        api::admin::deliveries::carriers()
    });
    let summary = move || {
        let running = counts
            .get()
            .and_then(Result::ok)
            .map(|counts| format!("{} en cours", order_number(counts.in_progress)));
        let carriers = carriers
            .get()
            .and_then(Result::ok)
            .map(|carriers| match carriers.len() {
                1 => "1 livreur".to_owned(),
                count => format!("{count} livreurs"),
            });
        [running, carriers]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ")
    };

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Livraisons"</h1>
                    <p class="admin-page-summary">{summary}</p>
                </div>
            </header>
            // Inside the panel while it covers the page, on narrow screens.
            {move || {
                page.order
                    .get()
                    .is_none()
                    .then(|| view! { <FormNotice notice=page.saving.notice /> })
            }}
            <Tabs page=page counts=counts />
            <div class="delivery-columns">
                <div class="delivery-main">
                    <List page=page />
                    <p class="delivery-hint">
                        <Icon name="sparkle" />
                        "Le modèle M4 crée une alerte, avec ses 3 principaux facteurs, quand une \
                         livraison risque d'être en retard."
                    </p>
                </div>
                <Panel page=page carriers=carriers />
            </div>
        </div>
    }
}
