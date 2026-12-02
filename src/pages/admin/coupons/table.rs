//! The coupons of the page.

use leptos::prelude::*;

use super::Page;
use crate::{
    api,
    components::ui::row_menu::RowMenu,
    data::admin::coupons::{self, CouponRow},
    format,
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        404 => Some("Ce coupon n'existe plus."),
        409 => Some("Une commande utilise ce coupon : il ne peut plus être supprimé."),
        _ => None,
    }
}

fn row(page: Page, coupon: CouponRow) -> impl IntoView + use<> {
    let id = coupon.id;
    let remove = move || {
        let task = async move {
            api::admin::coupons::delete(id).await?;
            page.reload();
            Ok(())
        };
        page.saving.run(task, "Coupon supprimé.", refused);
    };
    let label = format!("Actions du coupon {}", coupon.code);
    let target = coupons::target(&coupon);
    let minimum = coupons::minimum(&coupon);
    let period = coupons::period(&coupon);
    let usage = coupons::usage(&coupon);
    let status = coupons::status(&coupon);
    let discount = format::percent(&coupon.discount_percent);

    view! {
        <tr>
            <td class="coupon-ident">
                <code class="coupon-badge">{coupon.code}</code>
            </td>
            <td data-name="Cible">{target}</td>
            <td data-name="Remise" class="coupon-number">
                {discount}
            </td>
            <td data-name="Minimum (TND)" class="coupon-number">
                {minimum}
            </td>
            <td data-name="Validité">{period}</td>
            <td class="promotion-state">
                <span class=format!("promotion-status {}", coupon.state)>{status}</span>
            </td>
            <td data-name="Utilisation">{usage}</td>
            <td class="promotion-actions">
                <RowMenu label=label remove=remove />
            </td>
        </tr>
    }
}

#[component]
pub fn CouponTable(page: Page, items: Vec<CouponRow>) -> impl IntoView {
    view! {
        <table class="promotion-table coupon-table">
            <thead>
                <tr>
                    <th scope="col">"Code"</th>
                    <th scope="col">"Cible"</th>
                    <th scope="col" class="coupon-number">
                        "Remise"
                    </th>
                    <th scope="col" class="coupon-number">
                        "Minimum (TND)"
                    </th>
                    <th scope="col">"Validité"</th>
                    <th scope="col">"Statut"</th>
                    <th scope="col">"Utilisation"</th>
                    <th scope="col">
                        <span class="visually-hidden">"Actions"</span>
                    </th>
                </tr>
            </thead>
            <tbody>{items.into_iter().map(|coupon| row(page, coupon)).collect_view()}</tbody>
        </table>
    }
}
