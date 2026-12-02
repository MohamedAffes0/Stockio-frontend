//! Whether the product is sold, and whether it perishes.

use leptos::prelude::*;

use super::{fields::FORM, state::Sheet};
use crate::data::admin::product_form::Draft;

#[component]
pub fn Options(sheet: Sheet) -> impl IntoView {
    view! {
        <section class="card sheet-card" aria-labelledby="sheet-options">
            <h2 id="sheet-options">"Options"</h2>
            {switch(
                sheet,
                "Produit actif",
                "Visible dans la boutique",
                |draft| draft.active,
                |draft, on| draft.active = on,
            )}
            {switch(
                sheet,
                "Produit périssable",
                "Pris en compte par la prévision de la demande",
                |draft| draft.perishable,
                |draft, on| draft.perishable = on,
            )}
        </section>
    }
}

fn switch(
    sheet: Sheet,
    name: &'static str,
    note: &'static str,
    get: fn(&Draft) -> bool,
    set: fn(&mut Draft, bool),
) -> impl IntoView {
    view! {
        <label class="sheet-switch">
            <span>
                <strong>{name}</strong>
                <small>{note}</small>
            </span>
            <input
                type="checkbox"
                role="switch"
                form=FORM
                prop:checked=move || sheet.draft.with(get)
                on:change=move |event| {
                    let on = event_target_checked(&event);
                    sheet.draft.update(|draft| set(draft, on));
                }
            />
        </label>
    }
}
