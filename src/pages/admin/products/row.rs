//! One product: what it is, its price, its stock and how long it lasts.

use leptos::prelude::*;

use crate::{
    components::ui::icon::Icon,
    data::{
        admin::{
            coverage::{Level, coverage},
            products::{Stock, StockedProduct},
        },
        categories::Categories,
    },
    format::{self, order_number},
};

/// `"37.8"` becomes `"37,800"`: the column heading says the currency.
fn amount(price: &str) -> String {
    format::price(price).replace(" TND", "")
}

#[component]
pub fn ProductRow(product: StockedProduct) -> impl IntoView {
    let categories = expect_context::<Categories>().0;
    let category_id = product.category_id;
    let category = move || {
        let categories = categories.get()?.ok()?;
        let found = categories
            .into_iter()
            .find(|category| category.id == category_id)?;
        Some(found.name)
    };
    let cover = cover(&product);
    let former = product
        .promo_price
        .is_some()
        .then(|| amount(&product.unit_price));
    let price = amount(product.promo_price.as_ref().unwrap_or(&product.unit_price));
    let (level, warning) = match product.stock() {
        Stock::Out => ("product-stock out", Some("En rupture")),
        Stock::Low => ("product-stock low", Some("Sous le seuil")),
        Stock::Fine => ("product-stock", None),
    };
    let reference = match &product.brand {
        Some(brand) => format!("{} · {brand}", product.sku),
        None => product.sku.clone(),
    };
    let image = product.images.first().cloned();
    let (status, status_class) = if product.is_active {
        ("Actif", "product-status")
    } else {
        ("Inactif", "product-status inactive")
    };

    view! {
        <tr>
            <td class="product-ident">
                {match image {
                    Some(source) => view! { <img src=crate::api::asset(&source) alt="" loading="lazy" /> }.into_any(),
                    None => {
                        view! {
                            <span class="image-placeholder">
                                <Icon name="image" />
                            </span>
                        }
                            .into_any()
                    }
                }}
                <a href=format!("/admin/produits/{}", product.id)>
                    <strong>{product.name}</strong>
                    <span>{reference}</span>
                </a>
            </td>
            <td class="product-category">{category}</td>
            <td class="product-number" data-name="Prix (TND)">
                <span>{price}</span>
                // Said to screen readers, which do not announce the strike.
                {former
                    .map(|former| {
                        view! {
                            <del>
                                <span class="visually-hidden">"au lieu de "</span>
                                {former}
                            </del>
                        }
                    })}
            </td>
            <td class=format!("product-number {level}") data-name="Stock">
                <span>{order_number(product.stock_quantity.into())} " u."</span>
                {warning.map(|warning| view! { <small>{warning}</small> })}
            </td>
            <td class="product-number" data-name="Couverture">
                {cover}
            </td>
            <td class="product-state">
                <span class=status_class>{status}</span>
            </td>
        </tr>
    }
}

/// The spark marks a stock the forecast empties before a new delivery.
fn cover(product: &StockedProduct) -> impl IntoView + use<> {
    let Some(days) = product.cover_days else {
        return view! {
            <span aria-hidden="true">"—"</span>
            <span class="visually-hidden">"Pas de demande prévue"</span>
        }
        .into_any();
    };
    let cover = coverage(
        product.stock_quantity,
        Some(days),
        product.supplier_lead_days,
    );
    let name = cover.level.name();
    view! {
        <span class=cover.level.class() title=name>
            {(cover.level == Level::Short).then(|| view! { <Icon name="sparkle" /> })}
            {cover.text}
            <span class="visually-hidden">", " {name}</span>
        </span>
    }
    .into_any()
}
