//! The add-mode fields (password, role, carrier) and the edit-mode role badge.

use leptos::prelude::*;

use crate::{
    components::ui::{select_field::SelectField, text_field::TextField},
    data::{
        admin::{carriers::Vehicle, users::UserRole},
        shop::profile_options::GOVERNORATES,
    },
};

/// Read-only role and status badges rendered in edit mode.
pub fn role_badge(display_role: String, is_active: bool) -> impl IntoView {
    let role_enum = UserRole::from_str(&display_role);
    view! {
        <div class="field">
            <label>"Rôle"</label>
            <div class="user-form-role">
                {role_enum.map(|r| {
                    view! {
                        <span class=format!("user-role {}", r.badge_class())>{r.badge_label()}</span>
                    }
                })}
                {(!is_active).then(|| view! {
                    <span class="user-role user-role-inactive">"Inactif"</span>
                })}
            </div>
        </div>
    }
}

/// Password, role selector and optional carrier fields — shown only on creation.
#[component]
pub fn AddFields(
    password: RwSignal<String>,
    role: RwSignal<String>,
    company: RwSignal<String>,
    vehicle: RwSignal<Vehicle>,
    zone: RwSignal<String>,
) -> impl IntoView {
    let vehicles = move || {
        Vehicle::ALL.map(|choice| {
            view! {
                <option value=choice.slug() selected=move || vehicle.get() == choice>
                    {choice.name()}
                </option>
            }
        })
    };

    view! {
        <>
            <TextField
                id="user-password"
                label="Mot de passe"
                kind="password"
                autocomplete="new-password"
                value=password
                hint="8 caractères au moins. L'utilisateur pourra le changer."
            />
            <div class="field">
                <label for="user-role">"Rôle"</label>
                <select
                    id="user-role"
                    name="user-role"
                    on:change:target=move |event| {
                        role.set(event.target().value());
                    }
                >
                    <option value="client" selected=move || role.get() == "client">
                        "Client"
                    </option>
                    <option value="carrier" selected=move || role.get() == "carrier">
                        "Livreur"
                    </option>
                    <option value="admin" selected=move || role.get() == "admin">
                        "Administrateur"
                    </option>
                </select>
            </div>
            {move || {
                if role.get() == "carrier" {
                    let zones = GOVERNORATES.map(|n| (n.to_owned(), n.to_owned())).to_vec();
                    view! {
                        <>
                            <TextField
                                id="user-company"
                                label="Société"
                                kind="text"
                                autocomplete="off"
                                value=company
                            />
                            <div class="field">
                                <label for="user-vehicle">"Véhicule"</label>
                                <select
                                    id="user-vehicle"
                                    name="user-vehicle"
                                    on:change:target=move |event| {
                                        if let Some(choice) =
                                            Vehicle::from_slug(&event.target().value())
                                        {
                                            vehicle.set(choice);
                                        }
                                    }
                                >
                                    {vehicles()}
                                </select>
                            </div>
                            <SelectField id="user-zone" label="Zone" options=zones value=zone />
                        </>
                    }
                    .into_any()
                } else {
                    ().into_any()
                }
            }}
        </>
    }
}
