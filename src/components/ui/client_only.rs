//! Pages that only a client can use.

use leptos::prelude::*;
use leptos_router::{NavigateOptions, hooks::use_navigate};

use super::status_message::StatusMessage;
use crate::data::session::Session;

/// Sends a visitor, or a client who just logged out, to the login. Other
/// accounts are told why the page is empty.
#[component]
pub fn ClientOnly(
    /// Said to an admin or a carrier.
    refused: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    let session = expect_context::<Session>();
    let navigate = use_navigate();
    Effect::new(move |_| {
        if !session.restoring.get() && session.user.get().is_none() {
            let options = NavigateOptions {
                replace: true,
                ..Default::default()
            };
            navigate("/connexion", options);
        }
    });
    let is_client = Memo::new(move |_| session.user.get().map(|user| user.role == "client"));

    view! {
        {move || match is_client.get() {
            Some(true) => children().into_any(),
            Some(false) => view! { <StatusMessage text=refused /> }.into_any(),
            None => view! { <StatusMessage text="Chargement…" /> }.into_any(),
        }}
    }
}
