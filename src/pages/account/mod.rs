//! `/compte`: personal information, profile, privacy and password.

mod carrier_form;
mod identity;
mod interests;
mod password;
mod preferences;
mod profile_form;
mod suggestions_switch;
mod summary;

use leptos::prelude::*;
use leptos_router::{NavigateOptions, hooks::use_navigate};

use self::{
    carrier_form::CarrierDetails, identity::IdentityForm, password::PasswordForm,
    preferences::Preferences, summary::AccountSummary,
};
use crate::{
    components::ui::{icon::Icon, status_message::StatusMessage},
    data::session::Session,
};

#[component]
pub fn AccountPage() -> impl IntoView {
    let session = expect_context::<Session>();
    let navigate = use_navigate();
    // A visitor, or a client who just logged out, goes to the login.
    Effect::new(move |_| {
        if !session.restoring.get() && session.user.get().is_none() {
            let options = NavigateOptions {
                replace: true,
                ..Default::default()
            };
            navigate("/connexion", options);
        }
    });
    // Saving the information must not rebuild the forms: only follow who it is.
    let account = Memo::new(move |_| session.user.get().map(|user| (user.id, user.role)));

    view! {
        {move || match account.get() {
            Some((user_id, role)) => {
                view! { <AccountContent user_id=user_id role=role /> }.into_any()
            }
            None => view! { <StatusMessage text="Chargement de votre compte…" /> }.into_any(),
        }}
    }
}

#[component]
fn AccountContent(user_id: i64, role: String) -> impl IntoView {
    let session = expect_context::<Session>();
    let is_client = role == "client";
    let is_carrier = role == "carrier";

    // Read with the profile, and shown above it.
    let governorate = RwSignal::new(None::<String>);

    view! {
        <AccountSummary is_client=is_client governorate=governorate />
        <div class="container section account account-column">
            <IdentityForm user_id=user_id />
            {is_carrier.then(|| view! { <CarrierDetails user_id=user_id /> })}
            {is_client.then(|| view! { <Preferences governorate=governorate /> })}
            <PasswordForm user_id=user_id />
            <button
                type="button"
                class="button button-outline account-logout"
                on:click=move |_| session.close()
            >
                <Icon name="log-out" />
                "Se déconnecter"
            </button>
        </div>
    }
}
