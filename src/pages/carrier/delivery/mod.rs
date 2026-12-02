//! `/livreur/livraison/:id`: everything a carrier needs to make one delivery.

mod actions;
mod client;
mod detail;
mod parcel;

use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_params_map};

use self::detail::Detail;

use crate::{api, components::ui::status_message::StatusMessage, data::carrier_tour::Stop};

#[component]
pub fn CarrierDeliveryPage() -> impl IntoView {
    let params = use_params_map();
    let id = Memo::new(move |_| {
        params
            .read()
            .get("id")
            .and_then(|id| id.parse::<i64>().ok())
    });
    let found = LocalResource::new(move || async move {
        match id.get() {
            Some(id) => api::user::tour::one(id).await,
            None => Ok(None),
        }
    });

    view! {
        {move || match found.get() {
            None => view! { <StatusMessage text="Chargement de la livraison…" /> }.into_any(),
            Some(Err(_)) => {
                view! {
                    <StatusMessage
                        text="Impossible de charger la livraison."
                        retry=move |_| found.refetch()
                    />
                }
                    .into_any()
            }
            Some(Ok(None)) => {
                view! {
                    <div class="container delivery-missing">
                        <StatusMessage text="Cette livraison n'existe pas." />
                        <A href="/livreur" attr:class="button button-outline">"Retour à la tournée"</A>
                    </div>
                }
                    .into_any()
            }
            Some(Ok(Some(stop))) => view! { <Detail stop=stop found=found /> }.into_any(),
        }}
    }
}

type Found = LocalResource<Result<Option<Stop>, api::ApiError>>;
