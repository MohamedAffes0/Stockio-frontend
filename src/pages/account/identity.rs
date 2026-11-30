use leptos::{ev::SubmitEvent, prelude::*};

use crate::data::saving::Saving;
use crate::{
    api::{self, user::profile::Identity},
    components::ui::{form_notice::FormNotice, text_field::TextField},
    data::session::Session,
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        409 => Some("Un autre compte utilise déjà cet e-mail."),
        422 => Some("Vérifiez le nom et l'e-mail."),
        _ => None,
    }
}

/// Name, email and phone of any account.
#[component]
pub fn IdentityForm(user_id: i64) -> impl IntoView {
    let session = expect_context::<Session>();
    let saving = Saving::new();
    let user = session.user.get_untracked();
    let full_name = RwSignal::new(
        user.as_ref()
            .map(|u| u.full_name.clone())
            .unwrap_or_default(),
    );
    let email = RwSignal::new(user.as_ref().map(|u| u.email.clone()).unwrap_or_default());
    let phone = RwSignal::new(user.and_then(|u| u.phone).unwrap_or_default());

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let identity = Identity {
            full_name: full_name.get_untracked().trim().to_owned(),
            email: email.get_untracked().trim().to_owned(),
            phone: Some(phone.get_untracked().trim().to_owned()).filter(|phone| !phone.is_empty()),
        };
        let task = async move {
            let user = api::user::profile::save_identity(user_id, &identity).await?;
            // The header greets by the new name.
            session.user.set(Some(user));
            Ok(())
        };
        saving.run(task, "Informations enregistrées.", refused);
    };

    view! {
        <section class="account-card" aria-labelledby="identity-title">
            <h2 id="identity-title">"Informations personnelles"</h2>
            <form class="account-form" on:submit=submit>
                <div class="account-fields">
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
                </div>
                <FormNotice notice=saving.notice />
                <button type="submit" class="button button-primary" disabled=move || saving.sending.get()>
                    "Enregistrer"
                </button>
            </form>
        </section>
    }
}
