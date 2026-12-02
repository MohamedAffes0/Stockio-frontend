//! The `UserForm` component and its submit logic.

use leptos::{ev::SubmitEvent, prelude::*};
use leptos_router::hooks::use_navigate;

use super::{
    Start,
    fields::{AddFields, role_badge},
};
use crate::{
    api,
    components::ui::{form_notice::FormNotice, icon::Icon, text_field::TextField},
    data::{
        admin::{
            carriers::Vehicle,
            users::{CarrierInput, CreateUser, UpdateUser},
        },
        saving::Saving,
    },
};

pub fn refused(status: u16) -> Option<&'static str> {
    match status {
        404 => Some("Cet utilisateur n'existe plus."),
        409 => Some("Un compte existe déjà avec cette adresse e-mail."),
        422 => Some("Vérifiez les informations saisies."),
        _ => None,
    }
}

#[component]
pub fn UserForm(start: Start) -> impl IntoView {
    let saving = Saving::new();
    let id = start.id;
    let is_edit = id.is_some();
    let full_name = RwSignal::new(start.full_name);
    let email = RwSignal::new(start.email);
    let phone = RwSignal::new(start.phone);
    let password = RwSignal::new(String::new());
    let role = RwSignal::new(start.role.clone());
    let company = RwSignal::new(String::new());
    let vehicle = RwSignal::new(Vehicle::Voiture);
    let zone = RwSignal::new(String::new());
    let navigate = use_navigate();

    let display_role = start.role.clone();
    let is_active = start.is_active;
    let title = if is_edit {
        "Modifier le compte"
    } else {
        "Créer un compte"
    };
    let button_label = if is_edit {
        "Enregistrer"
    } else {
        "Créer le compte"
    };

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let navigate = navigate.clone();

        let full = full_name.get_untracked().trim().to_owned();
        let mail = email.get_untracked().trim().to_owned();
        let tel = {
            let p = phone.get_untracked().trim().to_owned();
            if p.is_empty() { None } else { Some(p) }
        };

        if full.is_empty() || mail.is_empty() {
            return saving
                .notice
                .set(Some(Err("Le nom complet et l'adresse e-mail sont requis.")));
        }

        if is_edit {
            let id = id.unwrap();
            let body = UpdateUser {
                email: mail,
                full_name: full,
                phone: tel,
            };
            let task = async move {
                api::admin::users::update(id, &body).await?;
                navigate("/admin/utilisateurs", Default::default());
                Ok(())
            };
            saving.run(task, "Compte mis à jour.", refused);
        } else {
            let pwd = password.get_untracked().trim().to_owned();
            if pwd.len() < 8 {
                return saving.notice.set(Some(Err(
                    "Le mot de passe doit contenir au moins 8 caractères.",
                )));
            }
            let role_val = role.get_untracked();
            let carrier = if role_val == "carrier" {
                let co = company.get_untracked().trim().to_owned();
                if co.is_empty() {
                    return saving
                        .notice
                        .set(Some(Err("La société est requise pour un livreur.")));
                }
                let z = zone.get_untracked().trim().to_owned();
                Some(CarrierInput {
                    company_name: co,
                    vehicle_type: vehicle.get_untracked().slug().to_owned(),
                    zone: if z.is_empty() { None } else { Some(z) },
                })
            } else {
                None
            };
            let body = CreateUser {
                email: mail,
                password: pwd,
                role: role_val,
                full_name: full,
                phone: tel,
                carrier,
            };
            let task = async move {
                api::admin::users::create(&body).await?;
                navigate("/admin/utilisateurs", Default::default());
                Ok(())
            };
            saving.run(task, "Compte créé.", refused);
        }
    };

    view! {
        <div class="admin-page">
            <nav class="admin-crumbs" aria-label="Fil d'Ariane">
                <ol>
                    <li>
                        <a href="/admin/utilisateurs">"Utilisateurs"</a>
                    </li>
                    <li aria-current="page">
                        <Icon name="chevron-right" />
                        {title}
                    </li>
                </ol>
            </nav>
            <header class="admin-page-head">
                <h1>{title}</h1>
            </header>
            <form class="card user-form" novalidate on:submit=submit>
                <TextField
                    id="user-name"
                    label="Nom complet"
                    kind="text"
                    autocomplete="off"
                    value=full_name
                />
                <TextField
                    id="user-email"
                    label="Adresse e-mail"
                    kind="email"
                    autocomplete="off"
                    value=email
                />
                <TextField
                    id="user-phone"
                    label="Téléphone"
                    kind="tel"
                    autocomplete="off"
                    value=phone
                    optional=true
                />
                {is_edit.then(|| role_badge(display_role.clone(), is_active))}
                {(!is_edit).then(|| view! {
                    <AddFields password=password role=role company=company vehicle=vehicle zone=zone />
                })}
                <FormNotice notice=saving.notice />
                <div class="user-form-actions">
                    <a class="button button-outline" href="/admin/utilisateurs">
                        "Annuler"
                    </a>
                    <button type="submit" class="button button-primary" disabled=saving.sending>
                        {button_label}
                    </button>
                </div>
            </form>
        </div>
    }
}
