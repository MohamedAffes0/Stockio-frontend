//! Rating how the order was delivered.

use leptos::prelude::*;

use crate::{
    api::{self, save::SaveError},
    components::ui::{form_notice::FormNotice, icon::Icon, star_buttons::StarButtons},
    data::{models::Delivery, saving::Saving},
};

fn refused(status: u16) -> Option<&'static str> {
    (status == 409).then_some("Vous pourrez noter la livraison une fois le colis reçu.")
}

fn words(rating: u8) -> &'static str {
    match rating {
        1 => "Très mauvaise",
        2 => "Mauvaise",
        3 => "Correcte",
        4 => "Très bien",
        _ => "Excellente",
    }
}

#[component]
pub fn DeliveryRating(delivery: Delivery) -> impl IntoView {
    let id = delivery.id;
    let saving = Saving::new();
    let current = RwSignal::new(delivery.client_rating);
    let rate = move |rating: u8| {
        let task = async move {
            api::shop::deliveries::rate(id, rating).await?;
            current.try_set(Some(rating));
            Ok::<(), SaveError>(())
        };
        saving.run(task, "Votre note est enregistrée.", refused);
    };
    // The sentence below the stars says it was saved: only failures are added.
    let failed = move || matches!(saving.notice.get(), Some(Err(_)));

    view! {
        <section class="order-box order-delivery-rating" aria-labelledby="delivery-rating-title">
            <Icon name="truck" />
            <h2 id="delivery-rating-title">"Comment s'est passée la livraison ?"</h2>
            <StarButtons
                current=current
                disabled=saving.sending
                on_choose=rate
                label="Note de la livraison"
            />
            <p role="status">
                {move || {
                    current.get().map(|rating| format!("{} · merci pour votre note", words(rating)))
                }}
            </p>
            <Show when=failed>
                <FormNotice notice=saving.notice />
            </Show>
        </section>
    }
}
