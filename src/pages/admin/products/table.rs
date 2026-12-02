//! The products of the page.

use leptos::prelude::*;

use super::row::ProductRow;
use crate::data::admin::products::StockedProduct;

#[component]
pub fn ProductTable(items: Vec<StockedProduct>) -> impl IntoView {
    view! {
        <table class="product-table">
            <thead>
                <tr>
                    <th scope="col">"Produit"</th>
                    <th scope="col">"Catégorie"</th>
                    <th scope="col" class="product-number">"Prix (TND)"</th>
                    <th scope="col" class="product-number">"Stock"</th>
                    <th scope="col" class="product-number">"Couverture prévue"</th>
                    <th scope="col">"Statut"</th>
                </tr>
            </thead>
            <tbody>
                {items
                    .into_iter()
                    .map(|product| view! { <ProductRow product=product /> })
                    .collect_view()}
            </tbody>
        </table>
    }
}
