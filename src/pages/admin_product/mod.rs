//! `/admin/produits/nouveau` and `/admin/produits/{id}`: one form to create a
//! product and to change it.

mod actions;
mod aside;
mod fields;
mod head;
mod images;
mod options;
mod sections;
mod state;
mod stock;

use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_params_map, use_query_map};

use self::{
    aside::Aside, head::Head, images::Images, options::Options, sections::Informations,
    sections::Prices, state::Sheet, stock::Stock,
};
use super::admin_gate::AdminGate;
use crate::{
    api,
    components::ui::{form_notice::FormNotice, status_message::StatusMessage},
    data::admin::product_sheet::ProductSheet,
};

const UNKNOWN: &str = "Ce produit n'existe pas.";

#[component]
pub fn AdminProductPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Chosen />
        </AdminGate>
    }
}

/// Rebuilt when the address leads to another product.
#[component]
fn Chosen() -> impl IntoView {
    let params = use_params_map();
    let path = use_location().pathname;
    // `Some(None)` creates; `None` is an address that is not a product.
    let asked = Memo::new(move |_| match params.read().get("id") {
        Some(id) => id.parse::<i64>().ok().map(Some),
        None => path.get().ends_with("/nouveau").then_some(None),
    });

    move || match asked.get() {
        Some(None) => view! { <Editor product=None /> }.into_any(),
        Some(Some(id)) => view! { <Loaded id=id /> }.into_any(),
        None => view! { <StatusMessage text=UNKNOWN /> }.into_any(),
    }
}

#[component]
fn Loaded(id: i64) -> impl IntoView {
    let product = LocalResource::new(move || api::admin::product_sheet::find(id));

    move || match product.get() {
        None => view! { <StatusMessage text="Chargement du produit…" /> }.into_any(),
        Some(Err(_)) => view! {
            <StatusMessage
                text="Impossible de charger ce produit."
                retry=move |_| product.refetch()
            />
        }
        .into_any(),
        Some(Ok(None)) => view! { <StatusMessage text=UNKNOWN /> }.into_any(),
        Some(Ok(Some(found))) => view! { <Editor product=Some(found) /> }.into_any(),
    }
}

#[component]
fn Editor(product: Option<ProductSheet>) -> impl IntoView {
    // Set by the creation, which leads here.
    let created = use_query_map().with_untracked(|query| query.get("cree").is_some());
    let sheet = Sheet::new(product, created);

    view! {
        <div class="admin-page product-sheet" class:creating=sheet.creating()>
            // The fields join it by its id: the stock has a form of its own.
            <form id=fields::FORM novalidate on:submit=move |event| actions::save(sheet, &event)></form>
            <Head sheet=sheet />
            <FormNotice notice=sheet.saving.notice />
            <div class="product-columns">
                <div class="product-main">
                    <Informations sheet=sheet />
                    <Prices sheet=sheet />
                    <Stock sheet=sheet />
                    {(!sheet.creating()).then(|| view! { <Images sheet=sheet /> })}
                    <Options sheet=sheet />
                </div>
                {sheet.id.map(|id| view! { <Aside sheet=sheet id=id /> })}
            </div>
        </div>
    }
}
