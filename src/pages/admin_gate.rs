//! Waits for the account of the admin before showing a page of the administration.

use leptos::prelude::*;

use crate::{components::ui::status_message::StatusMessage, data::session::Session};

#[component]
pub fn AdminGate(children: ChildrenFn) -> impl IntoView {
    let session = expect_context::<Session>();
    let is_admin = Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "admin"));

    view! {
        <Show
            when=move || is_admin.get()
            fallback=|| view! { <StatusMessage text="Chargement…" /> }
        >
            {children()}
        </Show>
    }
}
