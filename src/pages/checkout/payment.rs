//! The ways to pay that the backend knows. None is processed online: the
//! payment stays pending until the delivery.

use leptos::prelude::*;

use crate::components::ui::icon::Icon;

pub struct Method {
    /// Value sent to the backend.
    pub value: &'static str,
    pub label: &'static str,
    pub detail: &'static str,
    pub icon: &'static str,
}

pub const CASH: &str = "cash_on_delivery";

pub const METHODS: [Method; 4] = [
    Method {
        value: CASH,
        label: "Paiement à la livraison",
        detail: "En espèces, à la réception du colis",
        icon: "banknote",
    },
    Method {
        value: "card",
        label: "Carte bancaire",
        detail: "Visa, Mastercard ou carte locale",
        icon: "credit-card",
    },
    Method {
        value: "e_dinar",
        label: "e-Dinar",
        detail: "Carte e-Dinar de La Poste tunisienne",
        icon: "wallet",
    },
    Method {
        value: "bank_transfer",
        label: "Virement bancaire",
        detail: "Règlement par virement",
        icon: "landmark",
    },
];

#[component]
pub fn Payment(chosen: RwSignal<&'static str>) -> impl IntoView {
    view! {
        <fieldset class="checkout-step">
            <legend>
                <span class="step-number">"2"</span>
                "Paiement"
            </legend>
            {METHODS
                .iter()
                .map(|method| {
                    let value = method.value;
                    view! {
                        <label class="payment-method" class:chosen=move || chosen.get() == value>
                            <input
                                type="radio"
                                name="payment"
                                value=value
                                prop:checked=move || chosen.get() == value
                                on:change=move |_| chosen.set(value)
                            />
                            <Icon name=method.icon />
                            <span>
                                <strong>{method.label}</strong>
                                <small>{method.detail}</small>
                            </span>
                        </label>
                    }
                })
                .collect_view()}
        </fieldset>
    }
}
