//! One order: number, status, photos of what it holds and amount.

use futures_util::future::join_all;
use leptos::prelude::*;
use leptos_router::components::A;

use super::{Entry, footer::Footer};
use crate::{api, components::ui::icon::Icon, format};

/// Photos shown on a card.
const PHOTOS: usize = 3;

/// What the list of orders does not carry.
#[derive(Clone)]
struct Content {
    units: u64,
    /// Name and main photo of the first products.
    photos: Vec<(String, Option<String>)>,
}

async fn content(order_id: i64) -> Option<Content> {
    let order = api::orders::find(order_id).await.ok()?;
    let units = order
        .items
        .iter()
        .map(|item| u64::from(item.quantity))
        .sum();
    let photos = join_all(order.items.iter().take(PHOTOS).map(|item| async move {
        // A product no longer sold keeps its place, without a photo.
        let image = api::products::find(item.product_id)
            .await
            .ok()
            .and_then(|product| product.images.into_iter().next());
        (item.name.clone(), image)
    }))
    .await;
    Some(Content { units, photos })
}

/// Label and color of each value of `orders.status`.
fn badge(status: &str) -> (&'static str, &'static str) {
    match status {
        "pending" => ("En attente", "waiting"),
        "confirmed" => ("Confirmée", "moving"),
        "shipped" => ("En route", "moving"),
        "delivered" => ("Livrée", "done"),
        "cancelled" => ("Annulée", "stopped"),
        _ => ("Retournée", "stopped"),
    }
}

#[component]
pub fn OrderCard(entry: Entry, cancelled: Callback<()>) -> impl IntoView {
    let id = entry.order.id;
    let number = format!("Commande n° {}", format::order_number(id));
    let date = format::short_date(&entry.order.ordered_at);
    let total = format::price(&entry.order.total);
    let (status, color) = badge(&entry.order.status);
    let content = LocalResource::new(move || content(id));
    let found = move || content.get().flatten();
    let units = move || found().map(|content| format!(" · {}", format::articles(content.units)));

    view! {
        <li class="order-card">
            <div class="order-card-top">
                <div>
                    <h2>
                        <A href=format!("/commande/{id}")>{number}</A>
                    </h2>
                    <p>{date} {units}</p>
                </div>
                <span class=format!("order-badge {color}")>{status}</span>
            </div>
            <div class="order-card-content">
                <ul class="order-photos">
                    {move || {
                        found()
                            .map(|content| {
                                content
                                    .photos
                                    .into_iter()
                                    .map(|(name, image)| view! { <Photo name=name image=image /> })
                                    .collect_view()
                            })
                    }}
                </ul>
                <strong>{total}</strong>
            </div>
            <Footer entry=entry cancelled=cancelled />
        </li>
    }
}

#[component]
fn Photo(name: String, image: Option<String>) -> impl IntoView {
    view! {
        <li>
            {match image {
                Some(url) => view! { <img src=url alt=name loading="lazy" /> }.into_any(),
                None => {
                    view! {
                        <span role="img" aria-label=name>
                            <Icon name="image" />
                        </span>
                    }
                        .into_any()
                }
            }}
        </li>
    }
}
