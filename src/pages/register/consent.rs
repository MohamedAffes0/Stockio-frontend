use leptos::prelude::*;

/// Unchecked by default: profiling needs an explicit consent.
#[component]
pub fn Consent(accepted: RwSignal<bool>) -> impl IntoView {
    view! {
        <label class="consent">
            <input type="checkbox" bind:checked=accepted aria-describedby="consent-detail" />
            <span>
                <strong>"Recevoir des suggestions personnalisées"</strong>
                <span id="consent-detail">
                    "Facultatif. Vous pourrez changer d'avis à tout moment dans votre compte."
                </span>
            </span>
        </label>
    }
}
