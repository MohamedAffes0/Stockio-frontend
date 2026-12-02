//! Choosing the product of a promotion: search by name or reference.

use leptos::prelude::*;

use crate::{
    api,
    data::admin::{products::Filter, promotion_form::Chosen},
};

#[component]
pub fn ProductPicker(chosen: RwSignal<Option<Chosen>>) -> impl IntoView {
    let search = RwSignal::new(String::new());
    let found = LocalResource::new(move || {
        let search = search.get();
        async move {
            if search.trim().is_empty() {
                return Ok(Vec::new());
            }
            let filter = Filter {
                search,
                ..Filter::default()
            };
            api::admin::products::page(filter)
                .await
                .map(|page| page.items)
        }
    });

    view! {
        <div class="field">
            <label for="promotion-product">"Produit"</label>
            {move || match chosen.get() {
                Some((_, name)) => {
                    view! {
                        <p class="promotion-chosen">
                            <strong>{name}</strong>
                            <button
                                type="button"
                                class="button button-outline"
                                on:click=move |_| chosen.set(None)
                            >
                                "Changer"
                            </button>
                        </p>
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <input
                            id="promotion-product"
                            type="search"
                            autocomplete="off"
                            placeholder="Nom ou référence du produit"
                            bind:value=search
                        />
                        <ul class="promotion-results">
                            {move || match found.get() {
                                Some(Ok(items)) if items.is_empty() && !search.get().trim().is_empty() => {
                                    view! { <li class="field-hint">"Aucun produit trouvé."</li> }
                                        .into_any()
                                }
                                Some(Ok(items)) => {
                                    items
                                        .into_iter()
                                        .map(|product| {
                                            let name = format!("{} · {}", product.name, product.sku);
                                            let id = product.id;
                                            view! {
                                                <li>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            chosen.set(Some((id, name.clone())));
                                                            search.set(String::new());
                                                        }
                                                    >
                                                        <strong>{product.name}</strong>
                                                        <span>{product.sku}</span>
                                                    </button>
                                                </li>
                                            }
                                        })
                                        .collect_view()
                                        .into_any()
                                }
                                Some(Err(_)) => {
                                    view! {
                                        <li class="field-hint" role="alert">
                                            "Recherche indisponible."
                                        </li>
                                    }
                                        .into_any()
                                }
                                None => ().into_any(),
                            }}
                        </ul>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
