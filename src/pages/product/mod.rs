//! `/produits/{id}`.

mod add_to_cart;
mod breadcrumb;
mod gallery;
mod info;
mod promises;
mod rate;
mod ratings;
mod specs;
mod suggestions;

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use self::{
    breadcrumb::Breadcrumb, gallery::Gallery, info::ProductInfo, ratings::RatingsSection,
    suggestions::Suggestions,
};
use crate::{
    api,
    components::ui::status_message::StatusMessage,
    data::{categories::Categories, models::Product, session::Session},
};

const NOT_FOUND: &str = "Ce produit n'existe pas ou n'est plus en vente.";

#[component]
pub fn ProductPage() -> impl IntoView {
    let params = use_params_map();
    // The page is rebuilt when a link leads to another product.
    let id = Memo::new(move |_| {
        params
            .read()
            .get("id")
            .and_then(|id| id.parse::<i64>().ok())
    });

    view! {
        {move || match id.get() {
            Some(id) => view! { <ProductContent id=id /> }.into_any(),
            None => view! { <StatusMessage text=NOT_FOUND /> }.into_any(),
        }}
    }
}

#[component]
fn ProductContent(id: i64) -> impl IntoView {
    let product = LocalResource::new(move || api::shop::products::find_optional(id));

    view! {
        {move || match product.get() {
            None => view! { <StatusMessage text="Chargement du produit…" /> }.into_any(),
            Some(Err(_)) => {
                view! {
                    <StatusMessage
                        text="Impossible de charger ce produit."
                        retry=move |_| product.refetch()
                    />
                }
                    .into_any()
            }
            Some(Ok(None)) => view! { <StatusMessage text=NOT_FOUND /> }.into_any(),
            Some(Ok(Some(found))) => view! { <ProductView product=found /> }.into_any(),
        }}
    }
}

#[component]
fn ProductView(product: Product) -> impl IntoView {
    let id = product.id;
    let categories = expect_context::<Categories>().0;
    let category_id = product.category_id;
    let category = Signal::derive(move || {
        let list = categories.get()?.ok()?;
        let found = list
            .into_iter()
            .find(|category| category.id == category_id)?;
        Some(found.name)
    });
    // Raised after a rating, to read the ratings again.
    let version = RwSignal::new(0_u32);
    let session = expect_context::<Session>();
    let is_client =
        Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "client"));
    // Reloaded on login and logout.
    let reviews = LocalResource::new(move || {
        version.track();
        api::shop::reviews::list(id, is_client.get())
    });

    view! {
        <div class="container section">
            <Breadcrumb category=category name=product.name.clone() />
            <div class="product-page">
                <Gallery images=product.images.clone() name=product.name.clone() />
                <ProductInfo product=product category=category reviews=reviews />
            </div>
        </div>
        <Suggestions except=id />
        <RatingsSection product_id=id reviews=reviews version=version />
    }
}
