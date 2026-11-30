use leptos::prelude::*;

use crate::{
    api::{self, save::SaveError},
    components::ui::{form_notice::FormNotice, star_buttons::StarButtons},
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
            api::shop::reviews::rate(product_id, rating).await?;
            saved.try_set(Some(rating));
            version.try_update(|version| *version += 1);
            Ok::<(), SaveError>(())
        };
        saving.run(task, "Votre note est enregistrée.", refused);
    };

    view! {
        <div class="rate">
            <p>
                {move || match current() {
                    Some(rating) => format!("Votre note : {rating} sur 5"),
                    None => "Votre note".to_owned(),
                }}
            </p>
            <StarButtons
                current=Signal::derive(current)
                disabled=saving.sending
                on_choose=rate
                label="Votre note"
            />
            <FormNotice notice=saving.notice />
        </div>
    }
}
