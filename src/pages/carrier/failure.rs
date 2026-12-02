//! Failing a delivery: a red button, and the sheet that asks why.

use leptos::{ev, prelude::*, task::spawn_local};

use crate::{api, components::ui::icon::Icon};

/// Code sent to the backend, label, hint and icon of each reason.
const REASONS: [(&str, &str, &str, &str); 6] = [
    (
        "client_absent",
        "Client absent",
        "Personne au domicile, pas de réponse au téléphone",
        "user",
    ),
    (
        "adresse_incorrecte",
        "Adresse incorrecte",
        "Adresse introuvable ou incomplète",
        "map-pin",
    ),
    (
        "trafic",
        "Trafic",
        "Route bloquée ou embouteillage",
        "truck",
    ),
    ("meteo", "Météo", "Pluie, vent, route impraticable", "clock"),
    ("panne", "Panne", "Véhicule en panne", "truck"),
    ("autre", "Autre", "Préciser au dépôt", "headphones"),
];

/// Opens the sheet.
#[component]
pub fn FailButton(open: RwSignal<bool>) -> impl IntoView {
    view! {
        <button type="button" class="button tour-action fail-button" on:click=move |_| open.set(true)>
            "Échec de la livraison"
        </button>
    }
}

/// The reasons and the red confirmation; `done` runs with `"failed"` once saved.
/// Kept apart from the button: the sticky action bar would hide it.
#[component]
pub fn FailSheet(open: RwSignal<bool>, id: i64, done: Callback<&'static str>) -> impl IntoView {
    let reason = RwSignal::new(REASONS[0].0);
    let busy = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" {
            open.set(false);
        }
    });
    on_cleanup(move || escape.remove());
    let confirm = move |_| {
        busy.set(true);
        failed.set(false);
        spawn_local(async move {
            match api::user::tour::fail(id, reason.get_untracked()).await {
                Ok(()) => done.run("failed"),
                Err(_) => failed.set(true),
            }
            busy.set(false);
        });
    };

    view! {
        <div class="fail-backdrop" hidden=move || !open.get() on:click=move |_| open.set(false)></div>
        <aside
            class="fail-sheet"
            hidden=move || !open.get()
            role="dialog"
            aria-modal="true"
            aria-labelledby="fail-title"
        >
            <span class="fail-grip" aria-hidden="true"></span>
            <h2 id="fail-title">"Pourquoi la livraison a échoué ?"</h2>
            <p class="fail-note">
                "Obligatoire. Le colis revient au dépôt et la commande passe en « retournée »."
            </p>
            <fieldset class="fail-reasons">
                <legend class="visually-hidden">"Motif de l'échec"</legend>
                {REASONS
                    .map(|(code, label, hint, icon)| {
                        view! {
                            <label class="fail-reason">
                                <input
                                    type="radio"
                                    name="fail-reason"
                                    prop:checked=move || reason.get() == code
                                    on:change=move |_| reason.set(code)
                                />
                                <Icon name=icon />
                                <span>
                                    <strong>{label}</strong>
                                    <small>{hint}</small>
                                </span>
                            </label>
                        }
                    })
                    .collect_view()}
            </fieldset>
            <p class="tour-error" role="alert" hidden=move || !failed.get()>
                "Action impossible, réessayez."
            </p>
            <button
                type="button"
                class="button fail-confirm"
                disabled=move || busy.get()
                on:click=confirm
            >
                "Confirmer l'échec"
            </button>
        </aside>
    }
}
