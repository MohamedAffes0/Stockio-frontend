use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};

use super::message;
use crate::{
    api,
    components::ui::{icon::Icon, text_field::TextField},
    data::session::Session,
};

/// `error` receives what to say after a failure; the page shows it at the bottom.
#[component]
pub fn LoginForm(error: RwSignal<Option<String>>) -> impl IntoView {
    let session = expect_context::<Session>();
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let sending = RwSignal::new(false);

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        if sending.get_untracked() {
            return;
        }
        sending.set(true);
        error.set(None);
        spawn_local(async move {
            let result =
                api::user::auth::login(email.get_untracked().trim(), &password.get_untracked())
                    .await;
            // The user may have left the page meanwhile.
            sending.try_set(false);
            match result {
                // The page then leaves by itself.
                Ok(user) => session.user.set(Some(user)),
                Err(failure) => {
                    error.try_set(Some(message::of(&failure)));
                }
            }
        });
    };

    view! {
        <form class="auth-form" on:submit=submit>
            <TextField id="email" label="E-mail" kind="email" autocomplete="username" value=email />
            <TextField
                id="password"
                label="Mot de passe"
                kind="password"
                autocomplete="current-password"
                value=password
            />
            <button type="submit" class="button button-primary" disabled=move || sending.get()>
                {move || if sending.get() { "Connexion…" } else { "Se connecter" }}
                <Icon name="arrow-right" />
            </button>
        </form>
    }
}
