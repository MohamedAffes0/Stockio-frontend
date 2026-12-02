//! Where and whom to deliver.

use leptos::prelude::*;

use crate::{
    components::ui::icon::Icon, data::shop::profile_options::GOVERNORATES, format,
    pages::purchase::cart::totals::Totals,
};

/// The backend refuses longer addresses.
const MAX_ADDRESS_LENGTH: &str = "300";

#[component]
pub fn DeliveryFields(
    governorate: RwSignal<String>,
    address: RwSignal<String>,
    phone: RwSignal<String>,
    amounts: Memo<Option<Totals>>,
) -> impl IntoView {
    let fee = move || {
        let chosen = governorate.get();
        let destination = match chosen.is_empty() {
            true => "Livraison".to_owned(),
            false => format!("Livraison vers {chosen}"),
        };
        let fee = amounts.with(|amounts| amounts.as_ref().and_then(|totals| totals.shipping));
        match fee {
            Some(0) => format!("{destination} · offerte"),
            Some(fee) => format!("{destination} · {}", format::price(&format::amount(fee))),
            None => destination,
        }
    };

    view! {
        <fieldset class="checkout-step">
            <legend>
                <span class="step-number">"1"</span>
                "Livraison"
            </legend>
            <div class="field">
                <label for="delivery-governorate">"Gouvernorat"</label>
                <select
                    id="delivery-governorate"
                    required
                    aria-describedby="delivery-governorate-hint"
                    prop:value=governorate
                    on:change:target=move |event| governorate.set(event.target().value())
                >
                    <option value="">"Choisir"</option>
                    {GOVERNORATES
                        .map(|name| {
                            view! {
                                <option value=name selected=move || governorate.get() == name>
                                    {name}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
                <p class="field-hint" id="delivery-governorate-hint">
                    "Repris de votre profil · liste des 24 gouvernorats"
                </p>
            </div>
            <div class="field">
                <label for="delivery-address">"Adresse de livraison"</label>
                <input
                    id="delivery-address"
                    type="text"
                    autocomplete="street-address"
                    required
                    maxlength=MAX_ADDRESS_LENGTH
                    aria-describedby="delivery-address-hint"
                    bind:value=address
                />
                <p class="field-hint" id="delivery-address-hint">
                    "Rue, numéro, étage, repère (300 caractères max.)"
                </p>
            </div>
            <div class="field">
                <label for="delivery-phone">"Téléphone"</label>
                <input
                    id="delivery-phone"
                    type="tel"
                    autocomplete="tel"
                    required
                    pattern=r"\+?[0-9 ]{8,}"
                    aria-describedby="delivery-phone-hint"
                    bind:value=phone
                />
                <p class="field-hint" id="delivery-phone-hint">
                    "8 à 15 chiffres. Le livreur vous appelle avant de passer."
                </p>
            </div>
            <p class="delivery-fee">
                <Icon name="truck" />
                {fee}
            </p>
        </fieldset>
    }
}
