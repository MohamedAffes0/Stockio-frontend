//! The button creating the coupons, on a second click.

use leptos::{prelude::*, task::spawn_local, wasm_bindgen::JsValue};

use super::state::Page;
use crate::{
    api::{self, admin::targeting::SaveError},
    data::admin::targeting::{CampaignInput, valid_prefix},
    format::{order_number, short_day},
};

const DAY_MS: f64 = 86_400_000.0;
const MAX_DAYS: u32 = 366;

/// Now and `days` later, as the backend reads them.
fn validity(days: u32) -> (String, String) {
    let now = js_sys::Date::now();
    let at = |ms: f64| String::from(js_sys::Date::new(&JsValue::from_f64(ms)).to_iso_string());
    (at(now), at(now + f64::from(days) * DAY_MS))
}

#[component]
pub fn Create(
    page: Page,
    /// Clients getting a coupon.
    ids: Signal<Vec<i64>>,
    prefix: RwSignal<String>,
    days: RwSignal<String>,
    ready: Signal<bool>,
) -> impl IntoView {
    let confirming = RwSignal::new(false);
    let sending = RwSignal::new(false);
    let length = move || {
        let days: u32 = days.get().trim().parse().ok()?;
        (1..=MAX_DAYS).contains(&days).then_some(days)
    };
    let code = move || prefix.get().trim().to_uppercase();
    let count = move || ids.with(Vec::len);
    let blocked = move || {
        sending.get()
            || !ready.get()
            || count() == 0
            || length().is_none()
            || !valid_prefix(&code())
    };
    // A change has to be confirmed again.
    Effect::new(move |_| {
        ids.track();
        page.offer.track();
        prefix.track();
        days.track();
        confirming.set(false);
    });

    let create = move |_| {
        if !confirming.get_untracked() {
            confirming.set(true);
            return;
        }
        let Some(length) = length() else {
            return;
        };
        let offer = page.offer.get_untracked();
        let (starts_at, ends_at) = validity(length);
        let end = short_day(&ends_at).unwrap_or_default();
        let campaign = CampaignInput {
            client_ids: ids.get_untracked(),
            code_prefix: code(),
            discount_percent: offer.discount.to_string(),
            min_order_amount: offer.minimum.to_string(),
            starts_at,
            ends_at,
        };
        sending.set(true);
        page.notice.set(None);
        spawn_local(async move {
            let said = match api::admin::targeting::create(&campaign).await {
                Ok(created) => {
                    page.reload();
                    format!(
                        "Coupons personnels créés : {}. Dernier jour : {end}",
                        order_number(created as i64)
                    )
                }
                Err(SaveError::Refused(409)) => {
                    "Un de ces codes existe déjà : changez le préfixe.".to_owned()
                }
                Err(SaveError::Refused(_)) => "La campagne a été refusée.".to_owned(),
                Err(SaveError::SignedOut) => "Votre session a expiré.".to_owned(),
                Err(SaveError::Unavailable) => "Les coupons n'ont pas pu être créés.".to_owned(),
            };
            page.notice.try_set(Some(said));
            confirming.try_set(false);
            sending.try_set(false);
        });
    };

    view! {
        <button type="button" class="button button-primary" disabled=blocked on:click=create>
            {move || {
                let count = order_number(count() as i64);
                if confirming.get() {
                    format!("Confirmer la création de {count} coupons")
                } else {
                    format!("Créer {count} coupons personnels")
                }
            }}
        </button>
    }
}
