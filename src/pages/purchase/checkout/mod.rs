//! `/commande`: delivery, payment and confirmation of the cart, for clients.
//! `?coupon=` carries the code applied in the cart.

mod delivery;
pub mod payment;
mod recap;

use leptos::{ev::SubmitEvent, prelude::*};
use leptos_router::{
    NavigateOptions,
    hooks::{use_navigate, use_query_map},
};

use self::{delivery::DeliveryFields, payment::Payment, recap::Recap};
use crate::{
    api::{self, shop::orders::NewOrder},
    components::ui::{
        button_link::{ButtonLink, ButtonStyle},
        client_only::ClientOnly,
        icon::Icon,
        status_message::StatusMessage,
    },
    data::{models::Coupon, saving::Saving, session::Session, shop::shopper::Shopper},
    pages::purchase::cart::totals::totals,
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        409 => Some("Un article n'est plus disponible. Revoyez votre panier."),
        422 => Some("Vérifiez le gouvernorat, l'adresse, le téléphone et le code coupon."),
        _ => None,
    }
}

#[component]
pub fn CheckoutPage() -> impl IntoView {
    view! {
        <ClientOnly refused="Seuls les comptes clients peuvent commander.">
            <Checkout />
        </ClientOnly>
    }
}

#[component]
fn Checkout() -> impl IntoView {
    let shopper = expect_context::<Shopper>();
    // The cart may have changed in another tab.
    shopper.cart_changed();
    let filled = Memo::new(move |_| {
        shopper
            .cart
            .with(|cart| cart.as_ref().map(|cart| !cart.items.is_empty()))
    });

    view! {
        {move || match filled.get() {
            Some(true) => view! { <CheckoutForm /> }.into_any(),
            Some(false) => {
                view! {
                    <div class="container section checkout-empty">
                        <StatusMessage text="Votre panier est vide." />
                        <ButtonLink href="/catalogue" style=ButtonStyle::Primary>
                            "Voir le catalogue"
                            <Icon name="arrow-right" />
                        </ButtonLink>
                    </div>
                }
                    .into_any()
            }
            None if shopper.cart_failed.get() => {
                view! {
                    <StatusMessage
                        text="Impossible de charger votre panier."
                        retry=move |_| shopper.cart_changed()
                    />
                }
                    .into_any()
            }
            None => view! { <StatusMessage text="Chargement de votre panier…" /> }.into_any(),
        }}
    }
}

#[component]
fn CheckoutForm() -> impl IntoView {
    let shopper = expect_context::<Shopper>();
    let session = expect_context::<Session>();
    let navigate = use_navigate();
    let saving = Saving::new();
    let query = use_query_map();

    let governorate = RwSignal::new(String::new());
    let address = RwSignal::new(String::new());
    let phone = RwSignal::new(
        session
            .user
            .get_untracked()
            .and_then(|user| user.phone)
            .unwrap_or_default(),
    );
    let method = RwSignal::new(payment::CASH);
    // The profile may arrive after the page; a choice already made is kept.
    Effect::new(move |_| {
        let known = shopper
            .profile
            .get()
            .and_then(|profile| profile.governorate);
        if let Some(known) = known
            && governorate.with_untracked(String::is_empty)
        {
            governorate.set(known);
        }
    });

    let code = Memo::new(move |_| query.read().get("coupon"));
    let coupon = LocalResource::new(move || {
        let code = code.get();
        async move {
            match code {
                Some(code) => api::shop::coupons::find(&code).await.ok().flatten(),
                None => None,
            }
        }
    });
    let shipping = LocalResource::new(api::shop::shipping::terms);
    let amounts = Memo::new(move |_| {
        let terms = shipping.get().and_then(Result::ok);
        let coupon: Option<Coupon> = coupon.get().flatten();
        totals(&shopper.cart.get()?, coupon.as_ref(), terms.as_ref())
    });

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        // Only a coupon that applies is sent: the backend refuses the others.
        let applied = amounts
            .get_untracked()
            .is_some_and(|totals| totals.coupon.is_some());
        let order = NewOrder {
            governorate: governorate.get_untracked(),
            delivery_address: address.get_untracked().trim().to_owned(),
            delivery_phone: phone.get_untracked().trim().to_owned(),
            payment_method: method.get_untracked(),
            coupon_code: code.get_untracked().filter(|_| applied),
        };
        let navigate = navigate.clone();
        let task = async move {
            let placed = api::shop::orders::create(&order).await?;
            // Going back must not show the form of an order already placed.
            let options = NavigateOptions {
                replace: true,
                ..Default::default()
            };
            navigate(&format!("/commande/{}", placed.id), options);
            // The backend emptied the cart.
            shopper.cart_changed();
            Ok(())
        };
        saving.run(task, "Commande enregistrée.", refused);
    };

    view! {
        <div class="container checkout">
            <header class="checkout-heading">
                <a href="/panier" aria-label="Retour au panier">
                    <Icon name="chevron-left" />
                </a>
                <h1>"Finaliser la commande"</h1>
                <p>"Une seule étape"</p>
            </header>
            <form class="checkout-columns" on:submit=submit>
                <div>
                    <DeliveryFields
                        governorate=governorate
                        address=address
                        phone=phone
                        amounts=amounts
                    />
                    <Payment chosen=method />
                </div>
                <Recap amounts=amounts saving=saving />
            </form>
        </div>
    }
}
