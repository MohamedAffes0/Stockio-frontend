//! Who is connected, at the bottom of the menu: their account and the logout.

use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::session::Session, format};

#[component]
pub fn Profile() -> impl IntoView {
    let session = expect_context::<Session>();
    let name = move || {
        session
            .user
            .get()
            .map(|user| user.full_name)
            .unwrap_or_default()
    };

    view! {
        <div class="admin-profile">
            <a href="/compte">
                <span class="admin-initials" aria-hidden="true">
                    {move || format::initials(&name())}
                </span>
                <span class="admin-lines">
                    <strong>{name}</strong>
                    <small>"Administration"</small>
                </span>
            </a>
            <button
                type="button"
                aria-label="Se déconnecter"
                title="Se déconnecter"
                on:click=move |_| session.close()
            >
                <Icon name="log-out" />
            </button>
        </div>
    }
}
