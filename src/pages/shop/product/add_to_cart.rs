use leptos::prelude::*;

use crate::{
    api,
    components::ui::{
        button_link::{ButtonLink, ButtonStyle},
        form_notice::FormNotice,
        icon::Icon,
    },
    data::{models::Product, saving::Saving, session::Session, shop::shopper::Shopper},
    format,
};

/// Units that can be added at once.
const MAX_UNITS: i32 = 99;

fn refused(status: u16) -> Option<&'static str> {
    match status {
        409 => Some("Stock insuffisant pour cette quantité, panier compris."),
        404 => Some("Ce produit n'est plus en vente."),
        _ => None,
    }
}

/// A client chooses a quantity; a visitor is sent to the login. Other accounts
/// have no cart.
#[component]
pub fn AddToCart(product: Product) -> impl IntoView {
    let (product_id, in_stock) = (product.id, product.in_stock);
    let session = expect_context::<Session>();
    let saving = Saving::new();
    let shopper = expect_context::<Shopper>();
    let units = RwSignal::new(1);
    let add = move |_| {
        let chosen = units.get_untracked();
        let task = async move {
            api::shop::cart::add(product_id, chosen).await?;
            shopper.cart_changed();
            Ok(())
        };
        saving.run(task, "Ajouté à votre panier.", refused);
    };

    // What the chosen quantity costs.
    let (price, percent) = (
        StoredValue::new(product.unit_price),
        StoredValue::new(product.promo_percent),
    );
    let label = move || {
        let total = price.with_value(|price| {
            percent.with_value(|percent| format::line_total(price, percent.as_deref(), units.get()))
        });
        match total {
            Some(total) => format!("Ajouter au panier · {}", format::price(&total)),
            None => "Ajouter au panier".to_owned(),
        }
    };

    move || match session.user.get() {
        None if session.restoring.get() => ().into_any(),
        None => view! {
            <ButtonLink href="/connexion" style=ButtonStyle::Primary>
                "Se connecter pour commander"
                <Icon name="arrow-right" />
            </ButtonLink>
        }
        .into_any(),
        Some(user) if user.role != "client" => ().into_any(),
        Some(_) => view! {
            <div class="add-to-cart">
                <div class="quantity" role="group" aria-label="Quantité">
                    <button
                        type="button"
                        aria-label="Retirer une unité"
                        disabled=move || { units.get() <= 1 }
                        on:click=move |_| units.update(|units| *units -= 1)
                    >
                        "−"
                    </button>
                    <output aria-live="polite">{units}</output>
                    <button
                        type="button"
                        aria-label="Ajouter une unité"
                        disabled=move || { units.get() >= MAX_UNITS }
                        on:click=move |_| units.update(|units| *units += 1)
                    >
                        "+"
                    </button>
                </div>
                <button
                    type="button"
                    class="button button-primary"
                    disabled=move || !in_stock || saving.sending.get()
                    on:click=add
                >
                    {label}
                </button>
            </div>
            <FormNotice notice=saving.notice />
        }
        .into_any(),
    }
}
