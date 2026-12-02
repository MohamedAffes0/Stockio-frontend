use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};

use super::{consent::Consent, message};
use crate::{
    api::{self, user::register::NewAccount},
    components::ui::{icon::Icon, text_field::TextField},
    data::session::Session,
};

/// `error` receives what to say after a failure; the page shows it at the bottom.
#[component]
pub fn RegisterForm(error: RwSignal<Option<String>>) -> impl IntoView {
    let session = expect_context::<Session>();
    let full_name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let phone = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let consent = RwSignal::new(false);
    let sending = RwSignal::new(false);

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        if sending.get_untracked() {
            return;
        }
        sending.set(true);
        error.set(None);
        let account = NewAccount {
            full_name: full_name.get_untracked().trim().to_owned(),
            email: email.get_untracked().trim().to_owned(),
            password: password.get_untracked(),
            phone: Some(phone.get_untracked().trim().to_owned()).filter(|phone| !phone.is_empty()),
        };
        let consent = consent.get_untracked();
        spawn_local(async move {
            let result = api::user::register::register(&account, consent).await;
            // The user may have left the page meanwhile.
            sending.try_set(false);
            match result {
                // The page then leaves by itself.
                Ok(user) => session.user.set(Some(user)),
                Err(failure) => {
                    error.try_set(Some(message::of(&failure).to_owned()));
                }
            }
        });
    };

    view! {
        <form class="auth-form" on:submit=submit>
            <TextField id="full-name" label="Nom complet" kind="text" autocomplete="name" value=full_name />
            <TextField id="email" label="E-mail" kind="email" autocomplete="email" value=email />
            <TextField
                id="phone"
                label="Téléphone"
                kind="tel"
                autocomplete="tel"
                value=phone
                optional=true
                hint="Facultatif · utile au livreur"
            />
            <TextField
                id="password"
                label="Mot de passe"
                kind="password"
                autocomplete="new-password"
                value=password
                min_length=8_u32
                hint="8 caractères minimum"
            />
            <Consent accepted=consent />
            <button type="submit" class="button button-primary" disabled=move || sending.get()>
                {move || if sending.get() { "Création…" } else { "Créer mon compte" }}
                <Icon name="arrow-right" />
            </button>
        </form>
    }
}
