//! What was ordered and how the total is made.

use leptos::prelude::*;

use crate::{
    components::ui::icon::Icon,
    data::admin::order_detail::{self, OrderSheet, SheetLine},
    format,
};

fn line(line: SheetLine) -> impl IntoView {
    let before = line.before_promotion();
    let promotion = line
        .promo_percent
        .as_deref()
        .map(|percent| format!("−{} promotion", format::percent(percent)));
    let detail = format!(
        "{} · {} × {}",
        line.sku,
        line.quantity,
        format::price(&line.unit_price)
    );

    view! {
        <li>
            <span class="admin-order-image">
                {match line.image {
                    Some(url) => view! { <img src=crate::api::asset(&url) alt="" loading="lazy" /> }.into_any(),
                    None => view! { <Icon name="image" /> }.into_any(),
                }}
            </span>
            <p>
                <span>{line.name}</span>
                <small>{detail}</small>
                {promotion.map(|text| view! { <small class="admin-order-promo">{text}</small> })}
            </p>
            <p class="admin-order-price">
                <strong>{format::price(&line.line_total)}</strong>
                {before.map(|price| view! { <del>{price}</del> })}
            </p>
        </li>
    }
}

/// A discount, or `none` without one.
fn amount_row(label: String, amount: &str, none: &'static str) -> impl IntoView + use<> {
    let discount = order_detail::discount(amount);
    let class = if discount.is_some() {
        "discount"
    } else {
        "none"
    };

    view! {
        <div>
            <dt>{label}</dt>
            <dd class=class>{discount.unwrap_or_else(|| none.to_owned())}</dd>
        </div>
    }
}

#[component]
pub fn Items(order: OrderSheet) -> impl IntoView {
    let total_label = order.total_label();
    let coupon = match &order.coupon_code {
        Some(code) => format!("Coupon {code}"),
        None => "Coupon".to_owned(),
    };
    let free = format::thousandths(&order.shipping_fee) == Some(0);
    let shipping = if free {
        "Offerte".to_owned()
    } else {
        format::price(&order.shipping_fee)
    };

    view! {
        <section class="admin-order-card" aria-labelledby="order-items-title">
            <h2 id="order-items-title">"Articles (" {order.item_count} ")"</h2>
            <ul class="admin-order-lines">
                {order.items.into_iter().map(line).collect_view()}
            </ul>
            <dl class="admin-order-totals">
                <div>
                    <dt>"Articles"</dt>
                    <dd>{format::price(&order.subtotal)}</dd>
                </div>
                {amount_row("Promotions".to_owned(), &order.promo_discount, "Aucune")}
                {amount_row(coupon, &order.coupon_discount, "Aucun")}
                <div>
                    <dt>"Livraison vers " {order.governorate}</dt>
                    <dd>{shipping}</dd>
                </div>
                <div class="admin-order-total">
                    <dt>{total_label}</dt>
                    <dd>{format::price(&order.total)}</dd>
                </div>
            </dl>
        </section>
    }
}
