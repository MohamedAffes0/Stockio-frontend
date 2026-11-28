use leptos::prelude::*;

use super::rate::RateProduct;
use crate::{
    api::Remote,
    components::{
        product::rating::FiveStars,
        ui::{icon::Icon, status_message::StatusMessage},
    },
    data::{models::Reviews, session::Session},
};

/// Average, number of each rating, and the client's own.
#[component]
pub fn RatingsSection(
    product_id: i64,
    reviews: Remote<Reviews>,
    version: RwSignal<u32>,
) -> impl IntoView {
    let session = expect_context::<Session>();
    let is_client =
        Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "client"));

    let own = Signal::derive(move || reviews.get()?.ok()?.own_rating);

    view! {
        <section class="container section ratings" id="avis" aria-labelledby="ratings-title">
            <div class="ratings-summary">
                <h2 id="ratings-title">"Notes des clients"</h2>
                {move || reviews.get().and_then(Result::ok).map(average)}
                <p class="ratings-rule">"Seuls les clients ayant reçu ce produit peuvent le noter."</p>
                {move || {
                    is_client
                        .get()
                        .then(|| view! { <RateProduct product_id=product_id own=own version=version /> })
                }}
            </div>
            {move || match reviews.get() {
                None => view! { <StatusMessage text="Chargement des notes…" /> }.into_any(),
                Some(Err(_)) => {
                    view! {
                        <StatusMessage
                            text="Impossible de charger les notes."
                            retry=move |_| reviews.refetch()
                        />
                    }
                        .into_any()
                }
                Some(Ok(found)) if found.total == 0 => {
                    view! { <StatusMessage text="Aucune note pour le moment." /> }.into_any()
                }
                Some(Ok(found)) => distribution(found).into_any(),
            }}
        </section>
    }
}

fn average(reviews: Reviews) -> Option<impl IntoView> {
    let average = reviews.average?;
    let notes = if reviews.total < 2 { "note" } else { "notes" };
    Some(view! {
        <div class="ratings-average">
            <strong>{format!("{average:.1}").replace('.', ",")}</strong>
            <div>
                <FiveStars average=average />
                <p>{reviews.total} " " {notes}</p>
            </div>
        </div>
    })
}

/// One bar per rating, from 5 down to 1.
fn distribution(reviews: Reviews) -> impl IntoView {
    let total = u64::from(reviews.total.max(1));

    view! {
        <ul class="ratings-bars">
            {(1..=5_usize)
                .rev()
                .map(|rating| {
                    // Rounded to the nearest percent.
                    let count = u64::from(reviews.distribution[rating - 1]);
                    let percent = (count * 100 + total / 2) / total;
                    view! {
                        <li class:high={rating >= 4}>
                            <span class="ratings-label">
                                {rating}
                                <Icon name="star" />
                            </span>
                            <span class="ratings-track" aria-hidden="true">
                                <span style=format!("width: {percent}%")></span>
                            </span>
                            <span class="ratings-percent">{percent} " %"</span>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
