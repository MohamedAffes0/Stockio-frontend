//! The order to assign: the chosen one, or else the first waiting.

use leptos::prelude::*;

use super::{Page, form::AssignForm};
use crate::{
    api::{self, ApiError, Remote},
    components::ui::{form_notice::FormNotice, icon::Icon},
    data::admin::{assignment::Carrier, order_detail::OrderSheet},
    format::{self, order_number},
};

async fn read(chosen: Option<i64>) -> Result<Option<OrderSheet>, ApiError> {
    let id = match chosen {
        Some(id) => Some(id),
        None => api::admin::deliveries::waiting(0, 1)
            .await?
            .items
            .first()
            .map(|order| order.id),
    };
    match id {
        Some(id) => api::admin::orders::find(id).await,
        None => Ok(None),
    }
}

/// `"Sami Chebbi · Ariana · 118,900 TND à encaisser"`
fn summary(order: &OrderSheet) -> String {
    let total = format::price(&order.total);
    let total = match order.to_collect() {
        true => format!("{total} à encaisser"),
        false => total,
    };
    format!("{} · {} · {total}", order.client_name, order.governorate)
}

#[component]
pub fn Panel(page: Page, carriers: Remote<Vec<Carrier>>) -> impl IntoView {
    let order = LocalResource::new(move || {
        page.track();
        read(page.order.get())
    });
    // On narrow screens, the panel only opens for a chosen order.
    let open = move || page.order.get().is_some();
    let close = move || page.tab.get().address(None);

    view! {
        <a class="delivery-backdrop" class:open=open href=close aria-label="Fermer"></a>
        <aside class="delivery-panel" class:open=open aria-labelledby="assign-title">
            <header>
                <h2 id="assign-title">"Affecter un livreur"</h2>
                <a class="delivery-close" href=close aria-label="Fermer">
                    <Icon name="x" />
                </a>
            </header>
            {move || {
                page.order
                    .get()
                    .is_some()
                    .then(|| view! { <FormNotice notice=page.saving.notice /> })
            }}
            {move || content(page, order.get(), page.order.get().is_some(), carriers)}
        </aside>
    }
}

fn content(
    page: Page,
    order: Option<Result<Option<OrderSheet>, ApiError>>,
    chosen: bool,
    carriers: Remote<Vec<Carrier>>,
) -> AnyView {
    let note = |text: &'static str| view! { <p class="card-note">{text}</p> }.into_any();
    let order = match order {
        None => return note("Chargement de la commande…"),
        Some(Err(_)) => return note("Commande indisponible."),
        Some(Ok(None)) if chosen => return note("Cette commande n'existe pas."),
        Some(Ok(None)) => return note("Aucune commande à affecter."),
        Some(Ok(Some(order))) => order,
    };
    if !order.can_assign() {
        return note("Cette commande n'est pas à affecter.");
    }
    view! {
        <p class="delivery-order">
            <strong>"Commande n° " {order_number(order.id)} " · confirmée"</strong>
            <span>{summary(&order)}</span>
        </p>
        <AssignForm page=page order_id=order.id governorate=order.governorate carriers=carriers />
    }
    .into_any()
}
