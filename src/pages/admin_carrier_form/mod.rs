//! `/admin/livreurs/nouveau`: adds a carrier and its account.

use leptos::{ev::SubmitEvent, prelude::*};
use leptos_router::hooks::use_navigate;

use super::admin_gate::AdminGate;
use crate::{
    api,
    components::ui::{
        form_notice::FormNotice, icon::Icon, select_field::SelectField, text_field::TextField,
    },
    data::{
        admin::carriers::{CarrierForm, Vehicle},
        saving::Saving,
        shop::profile_options::GOVERNORATES,
    },
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        409 => Some("Un compte existe déjà avec cette adresse e-mail."),
        422 => Some("Vérifiez les informations saisies."),
        _ => None,
    }
}

#[component]
pub fn AdminCarrierFormPage() -> impl IntoView {
    view! {
        <AdminGate>
            <CarrierFormView />
        </AdminGate>
    }
}

#[component]
fn CarrierFormView() -> impl IntoView {
    let saving = Saving::new();
    let full_name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let phone = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let company = RwSignal::new(String::new());
    let vehicle = RwSignal::new(Vehicle::Voiture);
    let zone = RwSignal::new(String::new());
    let navigate = use_navigate();

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let form = CarrierForm {
            full_name: &full_name.get_untracked(),
            email: &email.get_untracked(),
            phone: &phone.get_untracked(),
            password: &password.get_untracked(),
            company: &company.get_untracked(),
            vehicle: vehicle.get_untracked(),
            zone: &zone.get_untracked(),
        };
        let body = match form.read() {
            Ok(body) => body,
            Err(wrong) => return saving.notice.set(Some(Err(wrong))),
        };
        let navigate = navigate.clone();
        let task = async move {
            api::admin::carriers::create(&body).await?;
            navigate("/admin/livreurs", Default::default());
            Ok(())
        };
        saving.run(task, "Livreur ajouté.", refused);
    };
    let vehicles = move || {
        Vehicle::ALL.map(|choice| {
            view! {
                <option value=choice.slug() selected=move || vehicle.get() == choice>
                    {choice.name()}
                </option>
            }
        })
    };
    let zones = GOVERNORATES
        .map(|name| (name.to_owned(), name.to_owned()))
        .to_vec();

    view! {
        <div class="admin-page">
            <nav class="admin-crumbs" aria-label="Fil d'Ariane">
                <ol>
                    <li>
                        <a href="/admin/livreurs">"Livreurs"</a>
                    </li>
                    <li aria-current="page">
                        <Icon name="chevron-right" />
                        "Nouveau livreur"
                    </li>
                </ol>
            </nav>
            <header class="admin-page-head">
                <h1>"Ajouter un livreur"</h1>
            </header>
            <form class="card carrier-form" novalidate on:submit=submit>
                <TextField id="carrier-name" label="Nom complet" kind="text" autocomplete="off" value=full_name />
                <TextField id="carrier-email" label="Adresse e-mail" kind="email" autocomplete="off" value=email />
                <TextField
                    id="carrier-phone"
                    label="Téléphone"
                    kind="tel"
                    autocomplete="off"
                    value=phone
                    optional=true
                />
                <TextField
                    id="carrier-password"
                    label="Mot de passe"
                    kind="password"
                    autocomplete="new-password"
                    value=password
                    hint="8 caractères au moins. Le livreur pourra le changer."
                />
                <TextField id="carrier-company" label="Société" kind="text" autocomplete="off" value=company />
                <div class="field">
                    <label for="carrier-vehicle">"Véhicule"</label>
                    <select
                        id="carrier-vehicle"
                        name="carrier-vehicle"
                        on:change:target=move |event| {
                            if let Some(choice) = Vehicle::from_slug(&event.target().value()) {
                                vehicle.set(choice);
                            }
                        }
                    >
                        {vehicles}
                    </select>
                </div>
                <SelectField id="carrier-zone" label="Zone" options=zones value=zone />
                <FormNotice notice=saving.notice />
                <div class="carrier-form-actions">
                    <a class="button button-outline" href="/admin/livreurs">
                        "Annuler"
                    </a>
                    <button type="submit" class="button button-primary" disabled=saving.sending>
                        "Ajouter le livreur"
                    </button>
                </div>
            </form>
        </div>
    }
}
