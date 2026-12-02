//! The promotions of the page.

use leptos::prelude::*;

use super::Page;
use crate::{
    api,
    components::ui::{icon::Icon, row_menu::RowMenu},
    data::admin::promotions::{self, PromotionRow, Tab},
    format,
};

fn refused(status: u16) -> Option<&'static str> {
    (status == 404).then_some("Cette promotion n'existe plus.")
}

fn row(page: Page, tab: Tab, promotion: PromotionRow) -> impl IntoView + use<> {
    let id = promotion.id;
    let remove = move || {
        let task = async move {
            api::admin::promotions::delete(id).await?;
            page.reload();
            Ok(())
        };
        page.saving.run(task, "Promotion supprimée.", refused);
    };
    let label = format!("Actions de la promotion de {}", promotion.product_name);
    let prices = promotions::prices(&promotion);
    let period = promotions::period(&promotion);
    let discount = format!("−{}", format::percent(&promotion.discount_percent));

    view! {
        <tr>
            <td class="promotion-ident">
                {match promotion.product_image {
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
                <a href=format!("/admin/produits/{}", promotion.product_id)>
                    <strong>{promotion.product_name}</strong>
                    <span>{promotion.product_sku}</span>
                </a>
            </td>
            <td data-name="Remise">
                <span class="promotion-discount">{discount}</span>
            </td>
            <td data-name="Prix (TND)">{prices}</td>
            <td data-name="Période">{period}</td>
            <td class="promotion-state">
                <span class=format!("promotion-status {}", tab.state())>{tab.status()}</span>
            </td>
            <td class="promotion-actions">
                <RowMenu label=label edit=Some(format!("/admin/promotions/{id}")) remove=remove />
            </td>
        </tr>
    }
}

#[component]
pub fn PromotionTable(page: Page, tab: Tab, items: Vec<PromotionRow>) -> impl IntoView {
    view! {
        <table class="promotion-table">
            <thead>
                <tr>
                    <th scope="col">"Produit"</th>
                    <th scope="col">"Remise"</th>
                    <th scope="col">"Prix (TND)"</th>
                    <th scope="col">"Période"</th>
                    <th scope="col">"Statut"</th>
                    <th scope="col">
                        <span class="visually-hidden">"Actions"</span>
                    </th>
                </tr>
            </thead>
            <tbody>
                {items.into_iter().map(|promotion| row(page, tab, promotion)).collect_view()}
            </tbody>
        </table>
    }
}
