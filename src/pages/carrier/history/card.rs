//! One finished delivery.

use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::carrier_history::Finished};

#[component]
pub fn HistoryCard(delivery: Finished) -> impl IntoView {
    let delivered = delivery.delivered();
    let late = delivery.late();
    let stars = delivery.client_rating.map(|rating| {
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
    });

    view! {
        <li class="history-card">
            <div>
                <h3>{format!("{} · {}", delivery.client_name, delivery.governorate)}</h3>
                <p class="history-numbers">{delivery.numbers()}</p>
                <p class:late=late>{delivery.summary()}</p>
                {stars}
            </div>
            <div class="history-side">
                <span class="history-badge" class:failed=!delivered>
                    {if delivered { "Livrée" } else { "Échec" }}
                </span>
                <p>{delivery.payment()}</p>
            </div>
        </li>
    }
}
