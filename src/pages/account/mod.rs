//! `/compte`: personal information, profile, privacy and password.

mod identity;
mod interests;
mod password;
mod preferences;
mod profile_form;
mod saving;
mod suggestions_switch;

use leptos::prelude::*;
use leptos_router::{NavigateOptions, hooks::use_navigate};

use self::{identity::IdentityForm, password::PasswordForm, preferences::Preferences};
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
    let account = Memo::new(move |_| {
        session
            .user
            .get()
            .map(|user| (user.id, user.role == "client"))
    });

    view! {
        {move || match account.get() {
            Some((user_id, is_client)) => {
                view! { <AccountContent user_id=user_id is_client=is_client /> }.into_any()
            }
            None => view! { <StatusMessage text="Chargement de votre compte…" /> }.into_any(),
        }}
    }
}

#[component]
fn AccountContent(user_id: i64, is_client: bool) -> impl IntoView {
    let session = expect_context::<Session>();

    view! {
        <div class="container section account">
            <div class="account-title">
                <h1>"Mon compte"</h1>
                <p>{move || session.user.get().map(|user| user.email)}</p>
            </div>
            <IdentityForm user_id=user_id />
            {is_client.then(|| view! { <Preferences /> })}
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
