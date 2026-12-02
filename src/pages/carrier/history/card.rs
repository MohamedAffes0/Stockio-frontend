//! One finished delivery.

use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::carrier_history::Finished};

/// The stars of the rating a client gave.
pub fn stars(rating: u8) -> impl IntoView {
    view! {
        <span class="history-stars" role="img" aria-label=format!("Note : {rating} sur 5")>
            {(1..=5_u8)
                .map(|star| {
                    view! {
                        <span class:filled=move || star <= rating>
                            <Icon name="star" />
                        </span>
                    }
                })
                .collect_view()}
        </span>
    }
}

/// A card; a click opens the delivery in `picked`.
#[component]
pub fn HistoryCard(delivery: Finished, picked: RwSignal<Option<Finished>>) -> impl IntoView {
    let delivered = delivery.delivered();
    let late = delivery.late();
    let rating = delivery.client_rating.map(stars);
    let chosen = delivery.clone();

    view! {
        <li>
            <button
                type="button"
                class="history-card"
                on:click=move |_| picked.set(Some(chosen.clone()))
            >
            <div>
                <h3>{format!("{} · {}", delivery.client_name, delivery.governorate)}</h3>
                <p class="history-numbers">{delivery.numbers()}</p>
                <p class:late=late>{delivery.summary()}</p>
                {rating}
            </div>
            <div class="history-side">
                <span class="history-badge" class:failed=!delivered>
                    {if delivered { "Livrée" } else { "Échec" }}
                </span>
                <p>{delivery.payment()}</p>
            </div>
            </button>
        </li>
    }
}
