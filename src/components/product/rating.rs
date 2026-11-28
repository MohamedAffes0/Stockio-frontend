use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::models::Rating};

#[component]
pub fn Stars(rating: Rating) -> impl IntoView {
    let average = format!("{:.1}", rating.average).replace('.', ",");
    let label = format!("Note {average} sur 5, {} avis", rating.count);

    view! {
        <p class="rating" role="img" aria-label=label>
            <Icon name="star" />
            <span>{average}</span>
            <span class="rating-count">"(" {rating.count} <span class="rating-word">" avis"</span> ")"</span>
        </p>
    }
}
