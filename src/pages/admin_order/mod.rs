//! `/admin/commandes/{id}`: one order, to confirm or cancel.

mod aside;
mod head;
mod history;
mod items;

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use self::{aside::Aside, head::Head, history::History, items::Items};
use super::admin_gate::AdminGate;
use crate::{
    api::{self, ApiError},
    components::ui::{form_notice::FormNotice, status_message::StatusMessage},
    data::{
        admin::{changes::AdminChanges, order_detail::OrderSheet},
        saving::Saving,
    },
};

const UNKNOWN: &str = "Cette commande n'existe pas.";

#[component]
pub fn AdminOrderPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Chosen />
        </AdminGate>
    }
}

/// Rebuilt when the address leads to another order.
#[component]
fn Chosen() -> impl IntoView {
    let params = use_params_map();
    let id = Memo::new(move |_| {
        params
            .read()
            .get("id")
            .and_then(|id| id.parse::<i64>().ok())
    });

    move || match id.get() {
        Some(id) => view! { <Loaded id=id /> }.into_any(),
        None => view! { <StatusMessage text=UNKNOWN /> }.into_any(),
    }
}

#[component]
fn Loaded(id: i64) -> impl IntoView {
    let order = LocalResource::new(move || api::admin::orders::find(id));
    // Kept here: the page below is built again after a change.
    let saving = Saving::new();
    let menu = expect_context::<AdminChanges>();
    // Reads the order again, and the counts of the menu.
    let changed = Callback::new(move |_| {
        menu.notify();
        order.refetch();
    });

    move || shown(order.get(), saving, changed, move || order.refetch())
}

fn shown(
    order: Option<Result<Option<OrderSheet>, ApiError>>,
    saving: Saving,
    changed: Callback<()>,
    retry: impl Fn() + Send + Sync + 'static,
) -> AnyView {
    match order {
        None => view! { <StatusMessage text="Chargement de la commande…" /> }.into_any(),
        Some(Err(_)) => view! {
            <StatusMessage text="Impossible de charger cette commande." retry=move |_| retry() />
        }
        .into_any(),
        Some(Ok(None)) => view! { <StatusMessage text=UNKNOWN /> }.into_any(),
        Some(Ok(Some(order))) => {
            let now = String::from(js_sys::Date::new_0().to_iso_string());
            view! {
                <div class="admin-page admin-order">
                    <Head order=order.clone() now=now.clone() saving=saving changed=changed />
                    <FormNotice notice=saving.notice />
                    <div class="admin-order-columns">
                        <div class="admin-order-column">
                            <Items order=order.clone() />
                            <History order=order.clone() now=now.clone() />
                        </div>
                        <Aside order=order now=now />
                    </div>
                </div>
            }
            .into_any()
        }
    }
}
