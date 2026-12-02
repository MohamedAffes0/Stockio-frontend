//! The new campaign: how many clients, what the coupon gives, and until when.

use leptos::prelude::*;

use super::{create::Create, labels, state::Page};
use crate::{
    data::admin::targeting::{Candidate, Offer, selection},
    format::order_number,
};

#[component]
fn Field(
    id: &'static str,
    label: &'static str,
    value: RwSignal<String>,
    /// `number` or `text`.
    kind: &'static str,
    #[prop(into)] hint: Signal<String>,
    #[prop(into, optional)] on_change: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <div class="field">
            <label for=id>{label}</label>
            <input
                id=id
                type=kind
                inputmode=(kind == "number").then_some("numeric")
                min=(kind == "number").then_some("0")
                aria-describedby=format!("{id}-hint")
                bind:value=value
                on:change=move |_| {
                    if let Some(on_change) = on_change {
                        on_change.run(());
                    }
                }
            />
            <p class="field-hint" id=format!("{id}-hint")>
                {move || hint.get()}
            </p>
        </div>
    }
}

/// `RETOUR-261201` on 1 December 2026.
fn default_prefix() -> String {
    let today = js_sys::Date::new_0();
    format!(
        "RETOUR-{:02}{:02}{:02}",
        today.get_full_year() % 100,
        today.get_month() + 1,
        today.get_date()
    )
}

#[component]
pub fn CampaignForm(
    page: Page,
    ranked: Memo<Option<Vec<Candidate>>>,
    /// The scores are those of the offer of the form.
    current: Memo<bool>,
) -> impl IntoView {
    let start = page.offer.get_untracked();
    let count = RwSignal::new(page.count.get_untracked().to_string());
    let discount = RwSignal::new(start.discount.to_string());
    let minimum = RwSignal::new(start.minimum.to_string());
    let prefix = RwSignal::new(default_prefix());
    // As long as the ML service watches for an order.
    let days = RwSignal::new("14".to_owned());

    Effect::new(move |_| {
        page.count.set(count.get().trim().parse().unwrap_or(0));
        page.shown.set(super::state::SHOWN);
    });
    // The ranking is computed again once a field is left, not at each key.
    let offer = Callback::new(move |()| {
        let read = Offer::read(&discount.get_untracked(), &minimum.get_untracked());
        if let Some(offer) = read.filter(|offer| *offer != page.offer.get_untracked()) {
            page.offer.set(offer);
        }
    });
    let readable = move || Offer::read(&discount.get(), &minimum.get()).is_some();

    let chosen = Memo::new(move |_| {
        let (count, excluded) = (page.count.get(), page.excluded.get());
        let found = ranked.with(|all| {
            all.as_ref().map(|all| {
                let found = selection(all, count, &excluded);
                (found.ids, found.gain)
            })
        });
        found.unwrap_or_default()
    });
    let count_hint = Signal::derive(move || {
        let wanted = page.count.get();
        let available = ranked.with(|all| all.as_ref().map(Vec::len));
        match (wanted, available) {
            (0, _) => "Indiquez au moins un client".to_owned(),
            (_, Some(available)) if wanted > available => {
                format!(
                    "{} clients disponibles seulement",
                    order_number(available as i64)
                )
            }
            _ => format!("Les {} premiers du classement", order_number(wanted as i64)),
        }
    });

    view! {
        <form class="card campaign" on:submit=|event| event.prevent_default()>
            <h2>"Nouvelle campagne"</h2>
            <Field id="campaign-count" label="Nombre de clients" value=count kind="number" hint=count_hint />
            <Field
                id="campaign-discount"
                label="Remise (%)"
                value=discount
                kind="number"
                hint=Signal::derive(|| "De 1 à 100".to_owned())
                on_change=offer
            />
            <Field
                id="campaign-minimum"
                label="Commande minimum (TND)"
                value=minimum
                kind="number"
                hint=Signal::derive(|| "En dinars entiers, 0 sans minimum".to_owned())
                on_change=offer
            />
            <Field
                id="campaign-days"
                label="Validité (jours)"
                value=days
                kind="number"
                hint=Signal::derive(|| "À partir de maintenant".to_owned())
            />
            <Field
                id="campaign-prefix"
                label="Préfixe des codes"
                value=prefix
                kind="text"
                hint=Signal::derive(move || {
                    format!("Codes : {}-n° du client", prefix.get().trim().to_uppercase())
                })
            />
            <div class="campaign-gain" role="status">
                <strong>
                    {move || {
                        chosen.with(|(_, gain)| labels::extra_orders(*gain))
                    }}
                </strong>
                <p>
                    {move || {
                        format!(
                            "Somme des gains de probabilité des {} clients choisis",
                            chosen.with(|(ids, _)| ids.len()),
                        )
                    }}
                </p>
            </div>
            <Show when=move || !readable()>
                <p class="targeting-warning" role="alert">
                    "Remise ou commande minimum à corriger."
                </p>
            </Show>
            <Create
                page=page
                ids=Signal::derive(move || chosen.with(|(ids, _)| ids.clone()))
                prefix=prefix
                days=days
                ready=Signal::derive(move || current.get() && readable())
            />
            <p class="field-hint">
                "Un code unique par client. Les clients qui ont déjà un coupon ouvert sont exclus."
            </p>
        </form>
    }
}
