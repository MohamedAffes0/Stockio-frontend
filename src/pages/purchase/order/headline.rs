//! The state of the order, said in one sentence.

use leptos::prelude::*;

use crate::{
    components::order::badge::OrderBadge,
    data::{models::Delivery, shop::order::PlacedOrder},
    format,
    pages::purchase::checkout::payment::CASH,
};

/// `"14.2"` becomes `"14,2 km depuis le dépôt"`.
fn distance(km: &str) -> String {
    format!("{} km depuis le dépôt", km.replace('.', ","))
}

fn on_the_way(delivery: Option<&Delivery>, now: &str) -> (String, String) {
    let promised = delivery.and_then(|delivery| delivery.promised_at.as_deref());
    // A date that has passed is not announced. Both are UTC, written alike.
    let upcoming = promised.filter(|date| date.get(..19) >= now.get(..19));
    let title = match upcoming.and_then(|date| format::day_from(date, now)) {
        Some(day) => format!("Votre colis arrive {day}"),
        None => "Votre colis est en route".to_owned(),
    };
    let details = [
        promised.and_then(|date| {
            let deadline = format::deadline(date, now)?;
            let hour = format::time(date)?;
            Some(match upcoming {
                Some(_) => format!("Livraison promise avant {hour}"),
                None => format!("Livraison promise {deadline}"),
            })
        }),
        delivery
            .and_then(|delivery| delivery.distance_km.as_deref())
            .map(distance),
    ];
    let details: Vec<String> = details.into_iter().flatten().collect();
    (title, details.join(" · "))
}

fn received(order: &PlacedOrder, delivery: Option<&Delivery>) -> (String, String) {
    let at = delivery.and_then(|delivery| delivery.delivered_at.as_deref());
    let title = match at.and_then(format::tunisian_day) {
        Some(day) => format!("Livrée le {day}"),
        None => "Commande livrée".to_owned(),
    };
    let hour = at.and_then(format::time).map(|hour| {
        match delivery.and_then(|delivery| delivery.carrier_company.as_deref()) {
            Some(carrier) => format!("À {hour}, par {carrier}"),
            None => format!("À {hour}"),
        }
    });
    let paid = (order.payment_status.as_deref() == Some("paid")).then(|| {
        match order.payment_method.as_deref() {
            Some(CASH) => "payée à la livraison".to_owned(),
            _ => "payée".to_owned(),
        }
    });
    let details: Vec<String> = [hour, paid].into_iter().flatten().collect();
    (title, details.join(" · "))
}

#[component]
pub fn Headline(order: PlacedOrder, delivery: Option<Delivery>, now: String) -> impl IntoView {
    let fixed = |title: &str, details: &str| (title.to_owned(), details.to_owned());
    let (title, details) = match order.status.as_str() {
        "pending" => fixed(
            "En attente de confirmation",
            "Nous vérifions votre commande.",
        ),
        "confirmed" => fixed("Votre commande est confirmée", "Elle part bientôt."),
        "shipped" => on_the_way(delivery.as_ref(), &now),
        "delivered" => received(&order, delivery.as_ref()),
        "cancelled" => fixed("Commande annulée", "Rien ne vous sera livré."),
        _ => fixed("Commande retournée", ""),
    };

    view! {
        <div class="order-headline">
            <OrderBadge status=order.status />
            <h2>{title}</h2>
            <p>{details}</p>
        </div>
    }
}
