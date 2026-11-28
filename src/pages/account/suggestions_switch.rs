use leptos::prelude::*;

use crate::components::ui::icon::Icon;

/// Consent to the use of the profile. Like the other fields, it is only saved
/// with the form.
#[component]
pub fn SuggestionsSwitch(accepted: RwSignal<bool>) -> impl IntoView {
    view! {
        <div class="suggestions-card">
            <label class="suggestions-switch">
                <Icon name="sparkle" />
                <span>
                    <strong id="suggestions-title">"Suggestions personnalisées"</strong>
                    <span>"Sélection IA sur l'accueil et le panier"</span>
                </span>
                <input
                    type="checkbox"
                    role="switch"
                    aria-labelledby="suggestions-title"
                    aria-describedby="suggestions-detail"
                    bind:checked=accepted
                />
            </label>
            // The backend always sends the purchases and the cart.
            <p id="suggestions-detail">
                "Nous utilisons vos achats et les informations ci-dessous pour vous proposer des produits. Désactivé, vos suggestions reposent seulement sur vos achats et votre panier."
            </p>
        </div>
    }
}
