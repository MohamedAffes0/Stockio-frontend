//! Where the page is, its title and its two buttons.

use leptos::prelude::*;

use super::{fields::FORM, state::Sheet};
use crate::{
    components::ui::{form_error::FormError, icon::Icon},
    data::{admin::product_sheet::ProductSheet, categories::Categories},
    format,
};

/// `ALI-0017 · créé le 19 août 2022`
fn subtitle(product: &ProductSheet) -> String {
    let day = format::tunisian_day(&product.created_at);
    let date = format::tunisian_iso_day(&product.created_at);
    match day.zip(date.as_deref().and_then(|date| date.get(..4))) {
        Some((day, year)) => format!("{} · créé le {day} {year}", product.sku),
        None => product.sku.clone(),
    }
}

#[component]
pub fn Head(sheet: Sheet) -> impl IntoView {
    let categories = expect_context::<Categories>().0;
    let saved = sheet.saved;
    let category = move || {
        let id = saved.get()?.category_id;
        let found = categories.get()?.ok()?.into_iter().find(|c| c.id == id)?;
        Some(found.name)
    };
    let title = move || saved.get().map_or("Nouveau produit".to_owned(), |p| p.name);
    // The shop does not show an inactive product.
    let sold = move || saved.get().filter(|p| p.is_active).map(|p| p.id);
    let save = if sheet.creating() {
        "Créer le produit"
    } else {
        "Enregistrer"
    };

    view! {
        <nav class="product-crumbs" aria-label="Fil d'Ariane">
            <ol>
                <li>
                    <a href="/admin/produits">"Produits"</a>
                </li>
                {move || {
                    category()
                        .map(|name| {
                            view! {
                                <li>
                                    <Icon name="chevron-right" />
                                    {name}
                                </li>
                            }
                        })
                }}
                <li aria-current="page">
                    <Icon name="chevron-right" />
                    {move || saved.get().map_or("Nouveau".to_owned(), |p| p.sku)}
                </li>
            </ol>
        </nav>
        <header class="admin-page-head">
            <div>
                <h1>{title}</h1>
                <p class="product-since">{move || saved.get().map(|p| subtitle(&p))}</p>
            </div>
            <div class="product-buttons">
                {move || {
                    sold()
                        .map(|id| {
                            view! {
                                <a class="button button-outline" href=format!("/produits/{id}")>
                                    "Voir dans la boutique"
                                </a>
                            }
                        })
                }}
                <button
                    type="submit"
                    form=FORM
                    class="button button-primary"
                    disabled=sheet.saving.sending
                >
                    {save}
                </button>
            </div>
        </header>
        <FormError error=sheet.wrong />
    }
}
