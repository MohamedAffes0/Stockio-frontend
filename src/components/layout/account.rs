use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::session::Session};

/// Link to the login for a visitor, to the account and the logout otherwise.
#[component]
pub fn Account() -> impl IntoView {
    let session = expect_context::<Session>();

    view! {
        <div class="header-accounts">
            {move || match session.user.get() {
                None => {
                    view! {
                        <a class="header-account" href="/connexion" aria-label="Se connecter">
                            <Icon name="user" />
                            <strong>"Se connecter"</strong>
                        </a>
                    }
                        .into_any()
                }
                Some(user) => {
                    let first_name = user
                        .full_name
                        .split_whitespace()
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                    view! {
                        <a class="header-account" href="/compte" aria-label="Mon compte">
                            <Icon name="user" />
                            <span class="header-lines">
                                <small>"Bonjour, " {first_name}</small>
                                <strong>"Mon compte"</strong>
                            </span>
                        </a>
                        <button
                            type="button"
                            class="header-account"
                            aria-label="Se déconnecter"
                            title="Se déconnecter"
                            on:click=move |_| session.close()
                        >
                            <Icon name="log-out" />
                        </button>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
