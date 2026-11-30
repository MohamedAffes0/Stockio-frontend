use leptos::{ev::SubmitEvent, prelude::*};

use crate::data::saving::Saving;
use crate::{
    api::{self, user::profile::PasswordChange},
    components::ui::{form_notice::FormNotice, text_field::TextField},
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        403 => Some("Le mot de passe actuel est incorrect."),
        422 => Some("Le nouveau mot de passe doit compter 8 caractères minimum."),
        _ => None,
    }
}

#[component]
pub fn PasswordForm(user_id: i64) -> impl IntoView {
    let saving = Saving::new();
    let current = RwSignal::new(String::new());
    let new = RwSignal::new(String::new());

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let change = PasswordChange {
            current_password: current.get_untracked(),
            new_password: new.get_untracked(),
        };
        let task = async move {
            api::user::profile::change_password(user_id, &change).await?;
            current.try_set(String::new());
            new.try_set(String::new());
            Ok(())
        };
        saving.run(task, "Mot de passe modifié.", refused);
    };

    view! {
        <section class="account-card" aria-labelledby="password-title">
            <h2 id="password-title">"Mot de passe"</h2>
            <form class="account-form" on:submit=submit>
                <div class="account-fields">
                    <TextField
                        id="current-password"
                        label="Mot de passe actuel"
                        kind="password"
                        autocomplete="current-password"
                        value=current
                    />
                    <TextField
                        id="new-password"
                        label="Nouveau mot de passe"
                        kind="password"
                        autocomplete="new-password"
                        value=new
                        min_length=8_u32
                        hint="8 caractères minimum"
                    />
                </div>
                <FormNotice notice=saving.notice />
                <button type="submit" class="button button-primary" disabled=move || saving.sending.get()>
                    "Changer le mot de passe"
                </button>
            </form>
        </section>
    }
}
