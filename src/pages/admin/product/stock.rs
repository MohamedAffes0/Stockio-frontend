//! The stock, changed by what arrives or leaves, and how to replenish it.

use leptos::{ev::SubmitEvent, prelude::*};

use super::{
    fields::{Field, part},
    state::Sheet,
};
use crate::{
    api,
    components::ui::form_notice::FormNotice,
    data::{admin::product_sheet::ProductSheet, saving::Saving},
    format::order_number,
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        409 => Some("Il n'y a pas assez d'unités à retirer."),
        404 => Some("Ce produit n'existe plus."),
        422 => Some("Ce nombre d'unités est refusé."),
        _ => None,
    }
}

/// As the list of products says it: only active products are short of stock.
fn warning(product: &ProductSheet) -> Option<String> {
    match product.stock_quantity {
        _ if !product.is_active => None,
        0 => Some("En rupture".to_owned()),
        units if units <= product.reorder_point => Some(format!(
            "Sous le seuil de réapprovisionnement ({} u.)",
            order_number(product.reorder_point.into())
        )),
        _ => None,
    }
}

#[component]
pub fn Stock(sheet: Sheet) -> impl IntoView {
    let new = sheet.creating();

    view! {
        <section class="card sheet-card" aria-labelledby="sheet-stock">
            <div>
                <h2 id="sheet-stock">"Stock et approvisionnement"</h2>
                {(!new)
                    .then(|| {
                        view! {
                            <p class="sheet-note">
                                "Le stock ne se modifie pas ici : utilisez « Ajuster le stock » pour ne pas écraser les commandes en cours"
                            </p>
                        }
                    })}
            </div>
            {sheet.id.map(|id| view! { <Current sheet=sheet id=id /> })}
            <div class="sheet-pair">
                {new
                    .then(|| {
                        view! {
                            <Field
                                sheet=sheet
                                id="stock"
                                label="Stock initial"
                                part=part!(stock)
                                unit="u."
                                keyboard="numeric"
                            />
                        }
                    })}
                <Field
                    sheet=sheet
                    id="reorder"
                    label="Seuil de réapprovisionnement"
                    part=part!(reorder_point)
                    unit="u."
                    keyboard="numeric"
                />
                <Field
                    sheet=sheet
                    id="lead"
                    label="Délai fournisseur"
                    part=part!(lead_days)
                    unit="jours"
                    keyboard="numeric"
                />
            </div>
        </section>
    }
}

/// The units in stock, and the form that changes them.
#[component]
fn Current(sheet: Sheet, id: i64) -> impl IntoView {
    let open = RwSignal::new(false);
    let typed = RwSignal::new(String::new());
    let saving = Saving::new();
    let units = move || {
        sheet
            .saved
            .get()
            .map_or(0, |product| product.stock_quantity)
    };
    let apply = move |event: SubmitEvent| {
        event.prevent_default();
        let Some(change) = typed
            .get_untracked()
            .trim()
            .parse::<i32>()
            .ok()
            .filter(|change| *change != 0)
        else {
            let wrong = "Écrivez un nombre entier : 50 pour ajouter, -3 pour retirer.";
            return saving.notice.set(Some(Err(wrong)));
        };
        let task = async move {
            let stock = api::admin::product_sheet::change_stock(id, change).await?;
            sheet.change(|product| product.stock_quantity = stock);
            sheet.menu.notify();
            typed.try_set(String::new());
            open.try_set(false);
            Ok(())
        };
        saving.run(task, "Stock mis à jour.", refused);
    };

    view! {
        <div class="stock-box">
            <p>
                <strong>
                    {move || {
                        let units = units();
                        let word = if units > 1 { "unités" } else { "unité" };
                        format!("{} {word} en stock", order_number(units.into()))
                    }}
                </strong>
                <span>{move || sheet.saved.get().and_then(|product| warning(&product))}</span>
            </p>
            <button
                type="button"
                class="button button-outline"
                aria-expanded=move || open.get().to_string()
                on:click=move |_| {
                    saving.notice.set(None);
                    open.update(|open| *open = !*open);
                }
            >
                {move || if open.get() { "Annuler" } else { "Ajuster le stock" }}
            </button>
            {move || {
                open.get()
                    .then(|| {
                        view! {
                            <form on:submit=apply>
                                <label for="change">"Unités ajoutées (négatif pour retirer)"</label>
                                <input
                                    id="change"
                                    type="text"
                                    inputmode="numeric"
                                    autocomplete="off"
                                    autofocus
                                    bind:value=typed
                                />
                                <button
                                    type="submit"
                                    class="button button-primary"
                                    disabled=saving.sending
                                >
                                    "Valider"
                                </button>
                            </form>
                        }
                    })
            }}
        </div>
        <FormNotice notice=saving.notice />
    }
}
