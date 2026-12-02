//! Company, vehicle and zone of a carrier. The form waits for the values the
//! backend holds: saving replaces all of them.

use leptos::{ev::SubmitEvent, prelude::*};

use crate::{
    api,
    components::ui::{
        form_notice::FormNotice, select_field::SelectField, status_message::StatusMessage,
        text_field::TextField,
    },
    data::{
        admin::carriers::Vehicle, carrier::CarrierProfile, saving::Saving,
        shop::profile_options::GOVERNORATES,
    },
};

fn refused(status: u16) -> Option<&'static str> {
    (status == 422).then_some("Vérifiez la société, le véhicule et la zone.")
}

#[component]
pub fn CarrierDetails(user_id: i64) -> impl IntoView {
    let profile = LocalResource::new(move || api::user::profile::carrier_profile(user_id));

    view! {
        <section class="account-card" aria-labelledby="carrier-title">
            <h2 id="carrier-title">"Activité de livraison"</h2>
            {move || match profile.get() {
                Some(Ok(found)) => view! { <CarrierForm user_id=user_id profile=found /> }.into_any(),
                Some(Err(_)) => {
                    view! {
                        <StatusMessage
                            text="Impossible de charger votre activité."
                            retry=move |_| profile.refetch()
                        />
                    }
                        .into_any()
                }
                None => view! { <StatusMessage text="Chargement de votre activité…" /> }.into_any(),
            }}
        </section>
    }
}

#[component]
fn CarrierForm(user_id: i64, profile: CarrierProfile) -> impl IntoView {
    let saving = Saving::new();
    let company = RwSignal::new(profile.company_name);
    let vehicle =
        RwSignal::new(Vehicle::from_slug(&profile.vehicle_type).unwrap_or(Vehicle::Voiture));
    let zone = RwSignal::new(profile.zone.unwrap_or_default());

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let company = company.get_untracked().trim().to_owned();
        if company.is_empty() {
            return saving.notice.set(Some(Err("Indiquez votre société.")));
        }
        let profile = CarrierProfile {
            company_name: company,
            vehicle_type: vehicle.get_untracked().slug().to_owned(),
            zone: Some(zone.get_untracked()).filter(|zone| !zone.is_empty()),
        };
        let task = async move { api::user::profile::save_carrier_profile(user_id, &profile).await };
        saving.run(task, "Activité enregistrée.", refused);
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
        <form class="account-form" novalidate on:submit=submit>
            <div class="account-fields">
                <TextField id="company" label="Société" kind="text" autocomplete="organization" value=company />
                <div class="field">
                    <label for="vehicle">"Véhicule"</label>
                    <select
                        id="vehicle"
                        name="vehicle"
                        on:change:target=move |event| {
                            if let Some(choice) = Vehicle::from_slug(&event.target().value()) {
                                vehicle.set(choice);
                            }
                        }
                    >
                        {vehicles}
                    </select>
                </div>
                <SelectField id="zone" label="Zone de livraison" options=zones value=zone />
            </div>
            <FormNotice notice=saving.notice />
            <button type="submit" class="button button-primary" disabled=move || saving.sending.get()>
                "Enregistrer"
            </button>
        </form>
    }
}
