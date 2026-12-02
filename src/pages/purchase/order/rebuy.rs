//! Putting the articles of an order back in the cart.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::{
    api::{self, save::SaveError},
    components::ui::{form_notice::FormNotice, icon::Icon},
    data::{
        saving::Saving,
        shop::{order::OrderLine, shopper::Shopper},
    },
};

fn refused(status: u16) -> Option<&'static str> {
    Some(match status {
        // Some were added: see `add_all`.
        206 => "Certains articles ne sont plus disponibles ; les autres sont dans votre panier.",
        _ => "Ces articles ne sont plus disponibles.",
    })
}

/// Adds what can still be bought. Refused with `206` if only a part could be.
async fn add_all(lines: Vec<(i64, i32)>) -> Result<(), SaveError> {
    let (mut added, mut missing) = (0, None);
    for (product_id, quantity) in lines {
        match api::shop::cart::add(product_id, quantity).await {
            Ok(()) => added += 1,
            Err(SaveError::Refused(status)) => missing = Some(status),
            Err(error) => return Err(error),
        }
    }
    match missing {
        None => Ok(()),
        Some(_) if added > 0 => Err(SaveError::Refused(206)),
        Some(status) => Err(SaveError::Refused(status)),
    }
}

#[component]
pub fn Rebuy(items: Vec<OrderLine>) -> impl IntoView {
    let saving = Saving::new();
    let shopper = expect_context::<Shopper>();
    let navigate = use_navigate();
    let lines: Vec<(i64, i32)> = items
        .iter()
        .map(|line| (line.product_id, line.quantity))
        .collect();
    let rebuy = move |_| {
        let (lines, navigate) = (lines.clone(), navigate.clone());
        let task = async move {
            let result = add_all(lines).await;
            shopper.cart_changed();
            result?;
            navigate("/panier", Default::default());
            Ok(())
        };
        saving.run(task, "Articles ajoutés au panier.", refused);
    };

    view! {
        <div class="order-rebuy">
            <button
                type="button"
                class="button button-primary"
                disabled=move || saving.sending.get()
                on:click=rebuy
            >
                "Racheter ces articles"
                <Icon name="arrow-right" />
            </button>
            <FormNotice notice=saving.notice />
        </div>
    }
}
