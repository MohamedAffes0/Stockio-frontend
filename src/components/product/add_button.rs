//! The "+" of a product card.

use std::time::Duration;

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::{
    api,
    components::ui::icon::Icon,
    data::{saving::Saving, session::Session, shop::shopper::Shopper},
};

/// How long the result stays on the card.
const SHOWN_FOR: Duration = Duration::from_secs(3);

fn refused(status: u16) -> Option<&'static str> {
    match status {
        409 => Some("Stock insuffisant"),
        404 => Some("Plus en vente"),
        _ => None,
    }
}

/// Adds one unit to the cart of a client; a visitor is sent to the login. Other
/// accounts have no cart, hence no button.
#[component]
pub fn AddButton(product_id: i64, name: String, in_stock: bool) -> impl IntoView {
    let session = expect_context::<Session>();
    let saving = Saving::new();
    let shopper = expect_context::<Shopper>();
    let navigate = use_navigate();
    let label = StoredValue::new(format!("Ajouter {name} au panier"));
    let added = move || matches!(saving.notice.get(), Some(Ok(_)));
    let add = move |_| match session.user.get_untracked() {
        None => navigate("/connexion", Default::default()),
        Some(_) => {
            let task = async move {
                api::shop::cart::add(product_id, 1).await?;
                shopper.cart_changed();
                Ok(())
            };
            saving.run(task, "Ajouté au panier", refused);
        }
    };

    Effect::new(move |_| {
        if saving.notice.get().is_some() {
            set_timeout(
                move || {
                    saving.notice.try_set(None);
                },
                SHOWN_FOR,
            );
        }
    });

    let hidden = move || session.user.get().is_some_and(|user| user.role != "client");

    view! {
        <button
            type="button"
            class="add-button"
            class:added=added
            class:hidden=hidden
            aria-label=label.get_value()
            disabled=move || !in_stock || saving.sending.get() || session.restoring.get()
            on:click=add
        >
            {move || view! { <Icon name=if added() { "check" } else { "plus" } /> }}
        </button>
        <p class="add-notice" role="status">
            {move || {
                saving
                    .notice
                    .get()
                    .map(|notice| {
                        let (Ok(text) | Err(text)) = notice;
                        view! { <span>{text}</span> }
                    })
            }}
        </p>
    }
}
