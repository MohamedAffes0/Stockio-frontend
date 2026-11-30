//! Resolving an alert, and computing the stock alerts again.

use std::time::Duration;

use leptos::{prelude::*, task::spawn_local};

use super::state::Page;
use crate::api::{self, admin::alerts::SaveError};

/// Time the job is given before reading the alerts again.
const JOB_DELAY: Duration = Duration::from_secs(4);

#[component]
pub fn Resolve(page: Page, id: i64) -> impl IntoView {
    let sending = RwSignal::new(false);
    let resolve = move |_| {
        sending.set(true);
        spawn_local(async move {
            match api::admin::alerts::resolve(id).await {
                Ok(()) => page.say("Alerte résolue."),
                Err(SaveError::Refused(409)) => page.say("Cette alerte était déjà résolue."),
                Err(SaveError::SignedOut) => page.say("Votre session a expiré."),
                Err(_) => {
                    page.say("L'alerte n'a pas pu être résolue.");
                    sending.try_set(false);
                    return;
                }
            }
            page.picked.try_set(None);
            page.reload();
        });
    };

    view! {
        <button type="button" class="button button-outline" disabled=sending on:click=resolve>
            "Marquer comme résolue"
        </button>
    }
}

#[component]
pub fn Recompute(page: Page) -> impl IntoView {
    let running = RwSignal::new(false);
    let recompute = move |_| {
        running.set(true);
        spawn_local(async move {
            match api::admin::alerts::recompute().await {
                Ok(()) => {
                    page.say("Recalcul lancé : la liste s'actualise dans quelques secondes.");
                    set_timeout(
                        move || {
                            running.try_set(false);
                            page.reload();
                        },
                        JOB_DELAY,
                    );
                }
                Err(error) => {
                    page.say(match error {
                        SaveError::Refused(409) => "Un calcul est déjà en cours.",
                        SaveError::SignedOut => "Votre session a expiré.",
                        _ => "Le service de prévision ne répond pas.",
                    });
                    running.try_set(false);
                }
            }
        });
    };

    view! {
        <button type="button" class="button button-outline" disabled=running on:click=recompute>
            "Recalculer les alertes de stock"
        </button>
    }
}
