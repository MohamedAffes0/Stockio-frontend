use leptos::prelude::*;

use crate::{
    api::{self, save::SaveError},
    components::ui::{form_notice::FormNotice, icon::Icon},
    data::saving::Saving,
};

fn refused(status: u16) -> Option<&'static str> {
    (status == 403).then_some("Vous pourrez noter ce produit après l'avoir reçu.")
}

/// One star per point: choosing one saves the rating. `own` is the rating the
/// client already gave.
#[component]
pub fn RateProduct(
    product_id: i64,
    own: Signal<Option<u8>>,
    version: RwSignal<u32>,
) -> impl IntoView {
    let saving = Saving::new();
    // Just saved, before the ratings are read again.
    let saved = RwSignal::new(None::<u8>);
    let current = move || saved.get().or_else(|| own.get());
    let rate = move |rating: u8| {
        let task = async move {
            api::reviews::rate(product_id, rating).await?;
            saved.try_set(Some(rating));
            version.try_update(|version| *version += 1);
            Ok::<(), SaveError>(())
        };
        saving.run(task, "Votre note est enregistrée.", refused);
    };

    view! {
        <div class="rate">
            <p id="rate-title">
                {move || match current() {
                    Some(rating) => format!("Votre note : {rating} sur 5"),
                    None => "Votre note".to_owned(),
                }}
            </p>
            <div class="rate-stars" role="group" aria-labelledby="rate-title">
                {(1..=5_u8)
                    .map(|rating| {
                        view! {
                            <button
                                type="button"
                                class:selected=move || { current().is_some_and(|own| rating <= own) }
                                aria-pressed=move || (current() == Some(rating)).to_string()
                                aria-label=format!("{rating} sur 5")
                                disabled=move || saving.sending.get()
                                on:click=move |_| rate(rating)
                            >
                                <Icon name="star" />
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <FormNotice notice=saving.notice />
        </div>
    }
}
