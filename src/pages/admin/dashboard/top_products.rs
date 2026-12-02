//! The five best selling products of the period.

use leptos::prelude::*;

use crate::{
    api::Remote,
    data::admin::dashboard::ProductSales,
    format::{grouped_amount, order_number},
};

#[component]
pub fn TopProducts(products: Remote<Vec<ProductSales>>) -> impl IntoView {
    view! {
        <section class="card top-products">
            <header class="card-head">
                <h2>"Meilleures ventes"</h2>
                <a href="/admin/produits">"Voir tout"</a>
            </header>
            {move || match products.get() {
                None => view! { <p class="card-note">"Chargement…"</p> }.into_any(),
                Some(Err(_)) => {
                    view! { <p class="card-note" role="alert">"Classement indisponible."</p> }
                        .into_any()
                }
                Some(Ok(products)) if products.is_empty() => {
                    view! { <p class="card-note">"Aucune vente sur la période."</p> }.into_any()
                }
                Some(Ok(products)) => view! { <Ranking products=products /> }.into_any(),
            }}
        </section>
    }
}

#[component]
fn Ranking(products: Vec<ProductSales>) -> impl IntoView {
    view! {
        <table>
            <thead>
                <tr>
                    <th scope="col">"#"</th>
                    <th scope="col">"Produit"</th>
                    <th scope="col">"Unités"</th>
                    <th scope="col">"Ventes (TND)"</th>
                </tr>
            </thead>
            <tbody>
                {products
                    .into_iter()
                    .enumerate()
                    .map(|(index, product)| {
                        view! {
                            <tr>
                                <td>{index + 1}</td>
                                <td>
                                    <span title=product.name.clone()>{product.name.clone()}</span>
                                    <small>{product.sku}</small>
                                </td>
                                <td>{order_number(product.units)}</td>
                                <td>{grouped_amount(&product.sales)}</td>
                            </tr>
                        }
                    })
                    .collect_view()}
            </tbody>
        </table>
    }
}
