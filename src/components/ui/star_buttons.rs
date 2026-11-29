//! Five stars to choose a rating.

use leptos::prelude::*;

use super::icon::Icon;

/// The stars up to `current` are filled; choosing one calls `on_choose`.
#[component]
pub fn StarButtons(
    #[prop(into)] current: Signal<Option<u8>>,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(into)] on_choose: Callback<u8>,
    /// What is rated, for screen readers.
    #[prop(into)]
    label: String,
) -> impl IntoView {
    view! {
        <div class="rate-stars" role="group" aria-label=label>
            {(1..=5_u8)
                .map(|rating| {
                    view! {
                        <button
                            type="button"
                            class:selected=move || current.get().is_some_and(|own| rating <= own)
                            aria-pressed=move || (current.get() == Some(rating)).to_string()
                            aria-label=format!("{rating} sur 5")
                            disabled=disabled
                            on:click=move |_| on_choose.run(rating)
                        >
                            <Icon name="star" />
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}
