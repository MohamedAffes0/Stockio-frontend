//! Choosing the client of a personal coupon: search by name or email.

use leptos::prelude::*;
use serde::Deserialize;

use crate::api::{ApiError, authorized};

/// A client as the user search returns them.
#[derive(Clone, Deserialize)]
struct ClientRow {
    id: i64,
    full_name: String,
    email: String,
}

#[derive(Clone, Deserialize)]
struct ClientList {
    items: Vec<ClientRow>,
}

async fn search(q: &str) -> Result<Vec<ClientRow>, ApiError> {
    let list: ClientList = authorized::get(&format!("/users?role=client&q={q}&limit=8")).await?;
    Ok(list.items)
}

/// The chosen client: its id and how it is named.
pub type ChosenClient = (i64, String);

#[component]
pub fn ClientPicker(chosen: RwSignal<Option<ChosenClient>>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let found = LocalResource::new(move || {
        let q = query.get();
        async move {
            if q.trim().is_empty() {
                return Ok(Vec::new());
            }
            search(q.trim()).await
        }
    });

    view! {
        <div class="field">
            <label for="coupon-client">"Client cible"</label>
            {move || match chosen.get() {
                Some((_, label)) => {
                    view! {
                        <p class="promotion-chosen">
                            <span>{label}</span>
                            <button
                                type="button"
                                class="button button-outline"
                                on:click=move |_| chosen.set(None)
                            >
                                "Changer"
                            </button>
                        </p>
                        <p class="field-hint">
                            "Coupon personnel · un seul usage autorisé."
                        </p>
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <input
                            id="coupon-client"
                            type="search"
                            autocomplete="off"
                            placeholder="Nom ou e-mail du client (vide = général)"
                            bind:value=query
                        />
                        {move || {
                            let q = query.get();
                            if q.trim().is_empty() {
                                return view! {
                                    <p class="field-hint">
                                        "Laissez vide pour un coupon général (tous les clients)."
                                    </p>
                                }
                                    .into_any();
                            }
                            match found.get() {
                                None => ().into_any(),
                                Some(Err(_)) => {
                                    view! {
                                        <p class="field-hint" role="alert">
                                            "Recherche indisponible."
                                        </p>
                                    }
                                        .into_any()
                                }
                                Some(Ok(items)) if items.is_empty() => {
                                    view! {
                                        <p class="field-hint">"Aucun client trouvé."</p>
                                    }
                                        .into_any()
                                }
                                Some(Ok(items)) => {
                                    view! {
                                        <ul class="promotion-results">
                                            {items
                                                .into_iter()
                                                .map(|client| {
                                                    let label = format!(
                                                        "{} · {}",
                                                        client.full_name,
                                                        client.email,
                                                    );
                                                    let id = client.id;
                                                    view! {
                                                        <li>
                                                            <button
                                                                type="button"
                                                                on:click=move |_| {
                                                                    chosen.set(Some((id, label.clone())));
                                                                    query.set(String::new());
                                                                }
                                                            >
                                                                <strong>{client.full_name}</strong>
                                                                <span>{client.email}</span>
                                                            </button>
                                                        </li>
                                                    }
                                                })
                                                .collect_view()}
                                        </ul>
                                    }
                                        .into_any()
                                }
                            }
                        }}
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
