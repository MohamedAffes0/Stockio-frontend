//! Asking why: a delivery failed, or arrives late. One sheet for both.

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

/// What the sheet is for.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// The delivery failed: a reason is required.
    Failure,
    /// The delivery is late and ends now: the reason tells why.
    Late,
}

impl Kind {
    fn title(self) -> &'static str {
        match self {
            Self::Failure => "Pourquoi la livraison a échoué ?",
            Self::Late => "Pourquoi la livraison est en retard ?",
        }
    }

    fn note(self) -> &'static str {
        match self {
            Self::Failure => {
                "Obligatoire. Le colis revient au dépôt et la commande passe en « retournée »."
            }
            Self::Late => {
                "Précisez la cause du retard. La livraison sera ensuite marquée comme livrée."
            }
        }
    }

    fn confirm(self) -> &'static str {
        match self {
            Self::Failure => "Confirmer l'échec",
            Self::Late => "Confirmer la livraison",
        }
    }

    fn status(self) -> &'static str {
        match self {
            Self::Failure => "failed",
            Self::Late => "delivered",
        }
    }
}

/// Opens a sheet; red for a failure.
#[component]
pub fn ReasonButton(open: RwSignal<bool>, label: &'static str, kind: Kind) -> impl IntoView {
    let failure = kind == Kind::Failure;
    view! {
        <button
            type="button"
            class="button tour-action"
            class:fail-button=failure
            class:button-primary=!failure
            on:click=move |_| open.set(true)
        >
            {label}
            {(!failure).then(|| view! { <Icon name="arrow-right" /> })}
        </button>
    }
}

/// The reasons and the confirmation; `done` runs with the status reached once
/// saved. Kept apart from the button: the sticky action bar would hide it.
#[component]
pub fn ReasonSheet(
    open: RwSignal<bool>,
    id: i64,
    kind: Kind,
    done: Callback<&'static str>,
) -> impl IntoView {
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
            match api::user::tour::end(id, kind.status(), reason.get_untracked()).await {
                Ok(()) => done.run(kind.status()),
                Err(_) => failed.set(true),
            }
            busy.set(false);
        });
    };

    view! {
        <div class="reason-backdrop" hidden=move || !open.get() on:click=move |_| open.set(false)></div>
        <aside
            class="reason-sheet"
            hidden=move || !open.get()
            role="dialog"
            aria-modal="true"
            aria-labelledby="reason-title"
        >
            <span class="reason-grip" aria-hidden="true"></span>
            <h2 id="reason-title">{kind.title()}</h2>
            <p class="reason-note">{kind.note()}</p>
            <fieldset class="reason-reasons">
                <legend class="visually-hidden">"Motif"</legend>
                {REASONS
                    .map(|(code, label, hint, icon)| {
                        view! {
                            <label class="reason-reason">
                                <input
                                    type="radio"
                                    name="delay-reason"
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
                class:button-primary=kind == Kind::Late
                class:fail-red=kind == Kind::Failure
                disabled=move || busy.get()
                on:click=confirm
            >
                {kind.confirm()}
            </button>
        </aside>
    }
}
