//! `/connexion`.

mod form;
mod message;

use leptos::prelude::*;

use self::form::LoginForm;
use crate::components::{
    layout::auth_layout::AuthLayout,
    ui::{
        button_link::{ButtonLink, ButtonStyle},
        form_error::FormError,
    },
};

#[component]
pub fn LoginPage() -> impl IntoView {
    let error = RwSignal::new(None::<String>);

    view! {
        <AuthLayout photo="/images/login.webp">
            <h1>"Bon retour"</h1>
            <p class="auth-intro">
                "Connectez-vous pour suivre vos commandes et retrouver vos coupons."
            </p>
            <LoginForm error=error />
            <p class="auth-separator">"ou"</p>
            <ButtonLink href="/inscription" style=ButtonStyle::Outline>
                "Créer un compte"
            </ButtonLink>
            <a class="auth-browse" href="/">
                "Parcourir sans compte"
            </a>
            <FormError error=error />
        </AuthLayout>
    }
}
