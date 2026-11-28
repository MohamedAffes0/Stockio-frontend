//! Frame of the login and signup pages: a photo above the form, beside it on
//! large screens, without the header and the menus of the shop.

use leptos::prelude::*;
use leptos_router::{NavigateOptions, hooks::use_navigate};

use super::logo::Logo;
use crate::data::session::Session;

#[component]
pub fn AuthLayout(
    /// URL of a picture from `public/images/`.
    photo: &'static str,
    children: Children,
) -> impl IntoView {
    let session = expect_context::<Session>();
    let navigate = use_navigate();
    // Leaves once connected, and when already connected.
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
                <img src=photo alt="" />
                <Logo />
            </div>
            <div class="auth-content">{children()}</div>
        </div>
    }
}
