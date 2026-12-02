//! What was ordered and what it costs.

use leptos::prelude::*;

use crate::{
    api,
    components::ui::icon::Icon,
    data::shop::order::{OrderLine, PlacedOrder},
    format,
    pages::purchase::checkout::payment::CASH,
};

/// The main photo of a product, or a placeholder if it is not sold any more.
#[component]
pub fn Thumbnail(product_id: i64) -> impl IntoView {
    let product = LocalResource::new(move || api::shop::products::find(product_id));
    let image = move || product.get()?.ok()?.images.into_iter().next();

    view! {
        <span class="order-thumbnail">
            {move || match image() {
                Some(url) => view! { <img src=crate::api::asset(&url) alt="" loading="lazy" /> }.into_any(),
                None => view! { <Icon name="image" /> }.into_any(),
            }}
        </span>
    }
}

/// `"9,900 TND"` for a line.
pub fn line_price(line: &OrderLine) -> Option<String> {
    Some(format::price(&format::amount(line.millimes()?)))
}

#[component]
pub fn Items(order: PlacedOrder) -> impl IntoView {
    let shipping = format::thousandths(&order.shipping_fee).unwrap_or_default();
    let total = format::thousandths(&order.total).unwrap_or_default();
    let lines: i64 = order.items.iter().filter_map(OrderLine::millimes).sum();
    // What the lines and the shipping do not explain comes from the coupon.
    let coupon = lines + shipping - total;
    let delivery = match shipping {
        0 => "Offerte".to_owned(),
        _ => format::price(&order.shipping_fee),
    };
    let cash = order.payment_method.as_deref() == Some(CASH);
    let due = match (order.status.as_str(), order.payment_status.as_deref()) {
        (_, Some("paid")) => "Payé",
        ("pending" | "confirmed" | "shipped", _) if cash => "À payer au livreur",
        _ => "Total",
    };

    view! {
        <section class="order-box order-items" aria-labelledby="items-title">
            <h2 id="items-title">"Articles"</h2>
            <ul>
                {order
                    .items
                    .into_iter()
                    .map(|line| {
                        let price = line_price(&line);
                        view! {
                            <li>
                                <Thumbnail product_id=line.product_id />
                                <p>
                                    {line.name}
                                    <small>{format!("× {}", line.quantity)}</small>
                                </p>
                                <strong>{price}</strong>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <dl>
                {(coupon > 0)
                    .then(|| {
                        view! {
                            <div>
                                <dt>"Coupon " {order.coupon_code}</dt>
                                <dd>{format!("− {}", format::price(&format::amount(coupon)))}</dd>
                            </div>
                        }
                    })}
                <div>
                    <dt>"Livraison"</dt>
                    <dd>{delivery}</dd>
                </div>
                <div class="order-due">
                    <dt>{due}</dt>
                    <dd>{format::price(&order.total)}</dd>
                </div>
            </dl>
        </section>
    }
}
