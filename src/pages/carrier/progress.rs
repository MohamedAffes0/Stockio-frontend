//! The button that starts, then ends, a delivery.

use leptos::{prelude::*, task::spawn_local};

use crate::{api, components::ui::icon::Icon};

/// Starts the delivery, or ends it once it is on the road; `done` runs after
/// the backend accepted the step, with the status reached.
#[component]
pub fn ProgressButton(id: i64, started: bool, done: Callback<&'static str>) -> impl IntoView {
    let busy = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let (label, next) = if started {
        ("Terminer la livraison", "delivered")
    } else {
        ("Démarrer la livraison", "in_transit")
    };
    let advance = move |_| {
        busy.set(true);
        failed.set(false);
        spawn_local(async move {
            match api::user::tour::progress(id, next).await {
                Ok(()) => done.run(next),
                Err(_) => failed.set(true),
            }
            busy.set(false);
        });
    };

    view! {
        <button
            type="button"
            class="button tour-action"
            class:button-primary=started
            class:button-outline=!started
            disabled=move || busy.get()
            on:click=advance
        >
            {label}
            <Icon name="arrow-right" />
        </button>
        <p class="tour-error" role="alert" hidden=move || !failed.get()>
            "Action impossible, réessayez."
        </p>
    }
}
