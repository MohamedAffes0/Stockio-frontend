use leptos::prelude::*;

use crate::data::models::Product;

#[component]
pub fn Specs(product: Product, category: Signal<Option<String>>) -> impl IntoView {
    let perishable = if product.is_perishable { "Oui" } else { "Non" };

    view! {
        <section class="specs" aria-labelledby="specs-title">
            <h2 id="specs-title">"Caractéristiques"</h2>
            <dl>
                {product
                    .brand
                    .map(|brand| view! { <div><dt>"Marque"</dt><dd>{brand}</dd></div> })}
                <div>
                    <dt>"Catégorie"</dt>
                    <dd>{category}</dd>
                </div>
                <div>
                    <dt>"Produit périssable"</dt>
                    <dd>{perishable}</dd>
                </div>
                <div>
                    <dt>"Référence"</dt>
                    <dd>{product.sku}</dd>
                </div>
            </dl>
        </section>
    }
}
