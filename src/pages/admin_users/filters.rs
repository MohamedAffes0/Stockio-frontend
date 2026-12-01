//! Search input and role tabs for the users list.

use std::time::Duration;

use leptos::prelude::*;

use super::Choices;
use crate::{
    api::Remote,
    components::ui::icon::Icon,
    data::admin::users::{UserCounts, UserRole},
    format::order_number,
};

const TYPING: Duration = Duration::from_millis(300);

#[component]
pub fn Filters(choices: Choices, counts: Remote<UserCounts>) -> impl IntoView {
    view! {
        <div class="user-filters">
            <Search choices=choices />
            <nav class="admin-tabs" aria-label="Rôle des utilisateurs">
                {role_link(choices, counts, None)}
                {UserRole::ALL.map(|role| role_link(choices, counts, Some(role)))}
            </nav>
        </div>
    }
}

fn role_link(
    choices: Choices,
    counts: Remote<UserCounts>,
    role: Option<UserRole>,
) -> impl IntoView {
    let count = move || {
        let counts = counts.get()?.ok()?;
        Some(role.map_or(counts.all, |r| r.count(&counts)))
    };
    let href = match role {
        Some(role) => format!("/admin/utilisateurs?role={}", role.slug()),
        None => "/admin/utilisateurs".to_owned(),
    };

    view! {
        <a
            href=href
            aria-current=move || (choices.role.get() == role).then_some("page")
        >
            {role.map_or("Tous", UserRole::label)}
            " "
            <span>{move || count().map(order_number)}</span>
        </a>
    }
}

#[component]
fn Search(choices: Choices) -> impl IntoView {
    let waiting = StoredValue::new(None::<TimeoutHandle>);
    let cancel = move || {
        if let Some(handle) = waiting.get_value() {
            handle.clear();
        }
    };
    let typed = move |event| {
        let text = event_target_value(&event);
        cancel();
        waiting
            .set_value(set_timeout_with_handle(move || choices.q.set(text), TYPING).ok());
    };
    on_cleanup(cancel);

    view! {
        <label class="user-search">
            <Icon name="search" />
            <input
                type="search"
                aria-label="Rechercher un utilisateur"
                placeholder="Nom, e-mail ou téléphone"
                on:input=typed
            />
        </label>
    }
}
