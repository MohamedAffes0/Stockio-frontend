//! The profile of a client is only edited once it has been read: saving
//! replaces all of it.

use leptos::prelude::*;

use super::profile_form::ProfileForm;
use crate::{api, components::ui::status_message::StatusMessage};

#[component]
pub fn Preferences(governorate: RwSignal<Option<String>>) -> impl IntoView {
    let profile = LocalResource::new(api::user::profile::client_profile);

    view! {
        <section class="account-card" aria-labelledby="profile-title">
            <h2 id="profile-title">"Profil et confidentialité"</h2>
            {move || match profile.get() {
                Some(Ok(found)) => {
                    governorate.set(found.governorate.clone());
                    view! { <ProfileForm profile=found saved_governorate=governorate /> }.into_any()
                }
                Some(Err(_)) => {
                    view! {
                        <StatusMessage
                            text="Impossible de charger votre profil."
                            retry=move |_| profile.refetch()
                        />
                    }
                        .into_any()
                }
                None => view! { <StatusMessage text="Chargement de votre profil…" /> }.into_any(),
            }}
        </section>
    }
}
