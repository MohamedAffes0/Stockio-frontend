//! The chosen delivery: everything known about it.

use leptos::prelude::*;

use super::card::stars;
use crate::{components::ui::icon::Icon, data::carrier_history::Finished, format};

#[component]
pub fn Detail(picked: RwSignal<Option<Finished>>, delivery: Finished) -> impl IntoView {
    let delivered = delivery.delivered();
    let day = |date: &Option<String>| {
        date.as_deref()
            .map_or_else(|| "—".to_owned(), format::tunisian_date_time)
    };
    let promised = day(&delivery.promised_at);
    let shipped = day(&delivery.shipped_at);
    let finished = day(&delivery.finished_at);
    let end = if delivered { "Livrée le" } else { "Échec le" };
    let distance = delivery
        .distance_km
        .as_deref()
        .map(|km| format!("{} km", km.trim_end_matches('0').trim_end_matches('.')));
    let address = delivery
        .delivery_address
        .clone()
        .unwrap_or_else(|| "Adresse non renseignée".to_owned());
    let phone = delivery
        .delivery_phone
        .clone()
        .map(|phone| (format!("tel:{phone}"), phone));
    let rating = delivery.client_rating.map(stars);
    let reason = delivery
        .reason()
        .map(|why| format!("{}{why}", if delivered { "Retard : " } else { "Motif : " }));

    view! {
        <header class="history-detail-head">
            <p>
                <span class="history-badge" class:failed=!delivered>
                    {if delivered { "Livrée" } else { "Échec" }}
                </span>
                <span>{delivery.numbers()}</span>
            </p>
            <button type="button" aria-label="Fermer" on:click=move |_| picked.set(None)>
                <Icon name="x" />
            </button>
        </header>
        <h2>{delivery.client_name.clone()}</h2>
        <p class="card-note">{delivery.governorate.clone()} " · " {address}</p>
        {phone
            .map(|(tel, phone)| {
                view! {
                    <a class="history-call" href=tel>
                        {phone}
                    </a>
                }
            })}
        <p class:late=delivery.late() class="history-detail-summary">
            {delivery.summary()}
        </p>
        {reason.map(|text| view! { <p class="history-detail-reason">{text}</p> })}
        <dl class="history-figures">
            {figure(format::price(&delivery.order_total), "total de la commande")}
            {figure(delivery.payment(), "paiement")} {figure(promised, "promise le")}
            {figure(shipped, "départ le")} {figure(finished, end)}
            {distance.map(|km| figure(km, "distance"))}
        </dl>
        {rating
            .map(|stars| {
                view! {
                    <p class="history-detail-rating">"Note du client " {stars}</p>
                }
            })}
    }
}

fn figure(value: String, name: &'static str) -> impl IntoView {
    view! {
        <div>
            <dt>{name}</dt>
            <dd>{value}</dd>
        </div>
    }
}
