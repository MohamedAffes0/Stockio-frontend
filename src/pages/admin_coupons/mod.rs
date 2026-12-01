//! `/admin/coupons`: the coupons by kind and period, and their deletion.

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
    data::{admin::coupons::Tab, saving::Saving},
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
pub fn AdminCouponsPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Coupons />
        </AdminGate>
    }
}

#[component]
fn Coupons() -> impl IntoView {
    let page = Page::new();
    // What was said about one tab does not hold for another.
    Effect::watch(
        move || page.tab.get(),
        move |_, _, _| page.saving.notice.set(None),
        false,
    );
    let counts = LocalResource::new(move || {
        page.track();
        api::admin::coupons::counts()
    });

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Coupons"</h1>
                    <p class="admin-page-summary">
                        "Codes généraux et coupons personnels · un usage par client"
                    </p>
                </div>
                <div class="admin-page-actions">
                    <a class="button button-outline" href="/admin/ciblage">
                        "Ciblage IA (M5)"
                    </a>
                    <a class="button button-primary" href="/admin/coupons/nouveau">
                        "Nouveau coupon"
                    </a>
                </div>
            </header>
            <FormNotice notice=page.saving.notice />
            <Tabs page=page counts=counts />
            <List page=page />
            {move || {
                let counts = counts.get()?.ok().filter(|counts| counts.personal > 0)?;
                Some(
                    view! {
                        <div class="coupon-campaign">
                            <Icon name="sparkle" />
                            <p>
                                <strong>{counts.personal_title()}</strong>
                                <span>{counts.usage()}</span>
                            </p>
                            <a class="button button-outline" href="/admin/ciblage">
                                "Préparer une campagne"
                            </a>
                        </div>
                    },
                )
            }}
        </div>
    }
}
