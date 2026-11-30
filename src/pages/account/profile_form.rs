use leptos::{ev::SubmitEvent, prelude::*};

use super::{interests::Interests, suggestions_switch::SuggestionsSwitch};
use crate::data::{saving::Saving, shop::shopper::Shopper};
use crate::{
    api,
    components::ui::{form_notice::FormNotice, select_field::SelectField, text_field::TextField},
    data::shop::{
        profile::ClientProfile,
        profile_options::{
            EDUCATION_LEVELS, GOVERNORATES, INCOME_BRACKETS, MARITAL_STATUSES, MAX_HOUSEHOLD_SIZE,
            OCCUPATIONS, Options, SEXES,
        },
    },
};

fn refused(status: u16) -> Option<&'static str> {
    (status == 422).then_some("Vérifiez la date de naissance et les champs du profil.")
}

fn owned(options: Options) -> Vec<(String, String)> {
    options
        .iter()
        .map(|(value, label)| (value.to_string(), label.to_string()))
        .collect()
}

/// A value shown and sent as it is.
fn same(values: impl IntoIterator<Item = String>) -> Vec<(String, String)> {
    values
        .into_iter()
        .map(|value| (value.clone(), value))
        .collect()
}

fn field(value: Option<String>) -> RwSignal<String> {
    RwSignal::new(value.unwrap_or_default())
}

/// An empty field is sent as no answer.
fn answer(value: RwSignal<String>) -> Option<String> {
    Some(value.get_untracked().trim().to_owned()).filter(|value| !value.is_empty())
}

#[component]
pub fn ProfileForm(
    profile: ClientProfile,
    /// Updated once the profile is saved.
    saved_governorate: RwSignal<Option<String>>,
) -> impl IntoView {
    let saving = Saving::new();
    let shopper = expect_context::<Shopper>();
    let consent = RwSignal::new(profile.consent_profiling);
    let birth_date = field(profile.birth_date);
    let sex = field(profile.sex);
    let governorate = field(profile.governorate);
    let city = field(profile.city);
    let occupation = field(profile.occupation);
    let education = field(profile.education_level);
    let marital = field(profile.marital_status);
    let household = field(profile.household_size.map(|size| size.to_string()));
    let income = field(profile.income_bracket);
    let interests = RwSignal::new(profile.interests);

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let profile = ClientProfile {
            birth_date: answer(birth_date),
            sex: answer(sex),
            governorate: answer(governorate),
            city: answer(city),
            occupation: answer(occupation),
            education_level: answer(education),
            marital_status: answer(marital),
            household_size: answer(household).and_then(|size| size.parse().ok()),
            income_bracket: answer(income),
            consent_profiling: consent.get_untracked(),
            interests: interests.get_untracked(),
        };
        let task = async move {
            api::user::profile::save_client_profile(&profile).await?;
            saved_governorate.try_set(profile.governorate);
            shopper.profile_changed();
            Ok(())
        };
        saving.run(task, "Profil enregistré.", refused);
    };

    view! {
        <p class="account-intro">"Tout est facultatif."</p>
        <form class="account-form" on:submit=submit>
            <SuggestionsSwitch accepted=consent />
            <div class="account-fields">
                <TextField
                    id="birth-date"
                    label="Date de naissance"
                    kind="date"
                    autocomplete="bday"
                    value=birth_date
                    optional=true
                />
                <SelectField id="sex" label="Sexe" options=owned(SEXES) value=sex />
                <SelectField
                    id="governorate"
                    label="Gouvernorat"
                    options=same(GOVERNORATES.map(str::to_owned))
                    value=governorate
                />
                <TextField
                    id="city"
                    label="Ville"
                    kind="text"
                    autocomplete="address-level2"
                    value=city
                    optional=true
                />
                <SelectField id="occupation" label="Activité" options=owned(OCCUPATIONS) value=occupation />
                <SelectField
                    id="education"
                    label="Niveau d'études"
                    options=owned(EDUCATION_LEVELS)
                    value=education
                />
                <SelectField
                    id="marital-status"
                    label="Situation familiale"
                    options=owned(MARITAL_STATUSES)
                    value=marital
                />
                <SelectField
                    id="household"
                    label="Personnes au foyer"
                    options=same((1..=MAX_HOUSEHOLD_SIZE).map(|size| size.to_string()))
                    value=household
                />
                <SelectField id="income" label="Tranche de revenu" options=owned(INCOME_BRACKETS) value=income />
            </div>
            <Interests chosen=interests />
            <FormNotice notice=saving.notice />
            <button type="submit" class="button button-primary" disabled=move || saving.sending.get()>
                "Enregistrer mon profil"
            </button>
        </form>
    }
}
