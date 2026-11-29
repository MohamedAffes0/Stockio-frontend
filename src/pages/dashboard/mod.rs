//! `/admin`: the dashboard. Its figures are not built yet.

use leptos::prelude::*;

use crate::{components::ui::status_message::StatusMessage, data::session::Session};

#[component]
pub fn DashboardPage() -> impl IntoView {
    let session = expect_context::<Session>();
    let is_admin = Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "admin"));

    view! {
        <Show
            when=move || is_admin.get()
            fallback=|| view! { <StatusMessage text="Chargement…" /> }
        >
            <section class="dashboard">
                <h1>"Tableau de bord"</h1>
                <p>"Le contenu du tableau de bord arrive bientôt."</p>
            </section>
        </Show>
    }
}
