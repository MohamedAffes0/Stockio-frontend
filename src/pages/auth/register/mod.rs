//! `/inscription`.

mod consent;
mod form;
mod message;

use leptos::prelude::*;

use self::form::RegisterForm;
use crate::components::{layout::auth_layout::AuthLayout, ui::form_error::FormError};

#[component]
pub fn RegisterPage() -> impl IntoView {
    let error = RwSignal::new(None::<String>);

    view! {
        <AuthLayout photo="/images/register.webp">
            <h1>"Créer un compte"</h1>
            <p class="auth-intro">
                "Commandez en quelques secondes et payez à la livraison."
            </p>
            <RegisterForm error=error />
            <p class="auth-switch">"Déjà client ? " <a href="/connexion">"Se connecter"</a></p>
            <FormError error=error />
        </AuthLayout>
    }
}
