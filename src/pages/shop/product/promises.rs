//! Delivery, payment and return.

use leptos::prelude::*;

use crate::{api, components::ui::icon::Icon, data::session::Session, format};

#[component]
pub fn Promises() -> impl IntoView {
    let session = expect_context::<Session>();
    let is_client =
        Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "client"));
    let shipping = LocalResource::new(api::shop::shipping::terms);
    // A client's governorate, from their profile.
    let governorate = LocalResource::new(move || {
        let client = is_client.get();
        async move {
            match client {
                true => api::user::profile::client_profile().await.ok()?.governorate,
                false => None,
            }
        }
    });
    let delivery = move || {
        let terms = shipping.get()?.ok()?;
        let place = governorate
            .get()
            .flatten()
            .map(|name| format!(" vers {name}"))
            .unwrap_or_default();
        Some((
            format!("Livraison{place} : {}", format::price(&terms.fee)),
            format!(
                "Offerte dès {} d'articles",
                format::price(&terms.free_threshold)
            ),
        ))
    };

    view! {
        <ul class="promises">
            {move || {
                delivery()
                    .map(|(title, detail)| view! { <Promise icon="truck" title=title detail=detail /> })
            }}
            <Promise
                icon="banknote"
                title="Paiement à la livraison"
                detail="En espèces, à la réception du colis"
            />
            <Promise
                icon="rotate-ccw"
                title="Retour possible à la livraison"
                detail="Refusez le colis s'il ne vous convient pas"
            />
        </ul>
    }
}

#[component]
fn Promise(
    icon: &'static str,
    #[prop(into)] title: String,
    #[prop(into)] detail: String,
) -> impl IntoView {
    view! {
        <li>
            <Icon name=icon />
            <div>
                <strong>{title}</strong>
                <span>{detail}</span>
            </div>
        </li>
    }
}
