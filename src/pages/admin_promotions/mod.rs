//! `/admin/promotions`: the promotions by period, and their deletion.

mod list;
mod table;
mod tabs;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use self::{list::List, tabs::Tabs};
use super::admin_gate::AdminGate;
use crate::{
    api,
    components::ui::{form_notice::FormNotice, icon::Icon},
    data::{admin::promotions::Tab, saving::Saving},
};

/// What the parts of the page share.
#[derive(Clone, Copy)]
struct Page {
    /// `?onglet=`
    tab: Memo<Tab>,
    saving: Saving,
    version: RwSignal<u32>,
}

impl Page {
    fn new() -> Self {
        let query = use_query_map();
        let tab = Memo::new(move |_| {
            query
                .with(|query| Tab::from_slug(&query.get("onglet")?))
                .unwrap_or_default()
        });
        Self {
            tab,
            saving: Saving::new(),
            version: RwSignal::new(0),
        }
    }

    /// Reads again after the next [`Page::reload`].
    fn track(self) {
        self.version.track();
    }

    /// Reads the list and the counts again.
    fn reload(self) {
        self.version.try_update(|version| *version += 1);
    }
}

#[component]
pub fn AdminPromotionsPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Promotions />
        </AdminGate>
    }
}

#[component]
fn Promotions() -> impl IntoView {
    let page = Page::new();
    // What was said about one tab does not hold for another.
    Effect::watch(
        move || page.tab.get(),
        move |_, _, _| page.saving.notice.set(None),
        false,
    );
    let counts = LocalResource::new(move || {
        page.track();
        api::admin::promotions::counts()
    });

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Promotions"</h1>
                    <p class="admin-page-summary">
                        {move || {
                            counts
                                .get()
                                .and_then(Result::ok)
                                .map(|counts| counts.summary())
                                .unwrap_or_default()
                        }}
                    </p>
                </div>
                <a class="button button-primary" href="/admin/promotions/nouveau">
                    "Nouvelle promotion"
                </a>
            </header>
            <FormNotice notice=page.saving.notice />
            <Tabs page=page counts=counts />
            <List page=page />
            <p class="promotion-hint">
                <Icon name="sparkle" />
                "Une promotion modifie les prévisions : le modèle M2 tient compte de la remise prévue."
            </p>
        </div>
    }
}
