//! `/connexion`: drawn without the header and the menus of the shop.

mod form;
mod message;

use leptos::prelude::*;
use leptos_router::{NavigateOptions, hooks::use_navigate};

use self::form::LoginForm;
use crate::{
    components::{
        layout::logo::Logo,
        ui::{
            button_link::{ButtonLink, ButtonStyle},
            icon::Icon,
        },
    },
    data::session::Session,
};

#[component]
pub fn LoginPage() -> impl IntoView {
    let session = expect_context::<Session>();
    let navigate = use_navigate();
    let error = RwSignal::new(None::<String>);
    // Leaves after a login, and when already connected.
    Effect::new(move |_| {
        if session.user.get().is_some() {
            let options = NavigateOptions {
                replace: true,
                ..Default::default()
            };
            navigate("/", options);
        }
    });

    view! {
        <div class="auth">
            <div class="auth-media">
                // A shop window; its source is in the README.
                <img src="/images/login.jpg" alt="" />
                <Logo />
            </div>
            <div class="auth-content">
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
                {move || {
                    error
                        .get()
                        .map(|text| {
                            view! {
                                <p class="form-error" role="alert">
                                    <Icon name="clock" />
                                    {text}
                                </p>
                            }
                        })
                }}
            </div>
        </div>
    }
}
