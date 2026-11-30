//! What the product is, and its prices.

use leptos::prelude::*;

use super::{
    fields::{FORM, Field, part},
    state::Sheet,
};
use crate::data::{admin::product_form::margin, categories::Categories};

#[component]
pub fn Informations(sheet: Sheet) -> impl IntoView {
    let new = sheet.creating();
    let hint = if new {
        "Unique, non modifiable après création"
    } else {
        "Non modifiable"
    };

    view! {
        <section class="card sheet-card" aria-labelledby="sheet-informations">
            <h2 id="sheet-informations">"Informations"</h2>
            <div class="sheet-pair">
                <Field sheet=sheet id="name" label="Nom" part=part!(name) />
                <Field sheet=sheet id="brand" label="Marque" part=part!(brand) />
                <CategoryField sheet=sheet />
                <Field sheet=sheet id="sku" label="Référence (SKU)" part=part!(sku) readonly=!new>
                    <p class="field-hint">{hint}</p>
                </Field>
            </div>
            <div class="field">
                <label for="description">"Description"</label>
                <textarea
                    id="description"
                    form=FORM
                    rows="3"
                    prop:value=move || sheet.draft.with(|draft| draft.description.clone())
                    on:input=move |event| {
                        let typed = event_target_value(&event);
                        sheet.draft.update(|draft| draft.description = typed);
                    }
                ></textarea>
            </div>
        </section>
    }
}

#[component]
fn CategoryField(sheet: Sheet) -> impl IntoView {
    let categories = expect_context::<Categories>().0;
    let chosen = move || sheet.draft.with(|draft| draft.category.clone());

    view! {
        <div class="field">
            <label for="category">"Catégorie"</label>
            <select
                id="category"
                form=FORM
                on:change=move |event| {
                    let value = event_target_value(&event);
                    sheet.draft.update(|draft| draft.category = value);
                }
            >
                <option value="" selected=move || chosen().is_empty()>
                    "Choisir une catégorie"
                </option>
                {move || {
                    categories
                        .get()
                        .and_then(Result::ok)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|category| {
                            let id = category.id.to_string();
                            let value = id.clone();
                            view! {
                                <option value=value selected=move || chosen() == id>
                                    {category.name}
                                </option>
                            }
                        })
                        .collect_view()
                }}
            </select>
        </div>
    }
}

#[component]
pub fn Prices(sheet: Sheet) -> impl IntoView {
    let margin = move || sheet.draft.with(|draft| margin(&draft.price, &draft.cost));

    view! {
        <section class="card sheet-card" aria-labelledby="sheet-prices">
            <div>
                <h2 id="sheet-prices">"Prix"</h2>
                <p class="sheet-note">
                    "Le prix affiché au client applique la meilleure promotion en cours"
                </p>
            </div>
            <div class="sheet-pair">
                <Field
                    sheet=sheet
                    id="price"
                    label="Prix de vente"
                    part=part!(price)
                    unit="TND"
                    keyboard="decimal"
                />
                <Field
                    sheet=sheet
                    id="cost"
                    label="Prix d'achat"
                    part=part!(cost)
                    unit="TND"
                    keyboard="decimal"
                >
                    <p class="field-hint">{margin}</p>
                </Field>
            </div>
        </section>
    }
}
