//! `/panier`, for clients.

mod line;
mod shipping_progress;
mod suggestions;
mod summary;
mod totals;

use std::collections::HashMap;

use futures_util::future::join_all;
use leptos::prelude::*;
use leptos_router::{NavigateOptions, hooks::use_navigate};

use self::{
    line::Line, shipping_progress::ShippingProgress, suggestions::CartSuggestions,
    summary::Summary, totals::totals,
};
use crate::{
    api,
    components::ui::{
        button_link::{ButtonLink, ButtonStyle},
        icon::Icon,
        status_message::StatusMessage,
    },
    data::{models::Coupon, session::Session, shopper::Shopper},
    format,
};

#[component]
pub fn CartPage() -> impl IntoView {
    let session = expect_context::<Session>();
    let navigate = use_navigate();
    // A visitor, or a client who just logged out, goes to the login.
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
            Some(true) => view! { <CartContent /> }.into_any(),
            Some(false) => {
                view! { <StatusMessage text="Seuls les comptes clients ont un panier." /> }.into_any()
            }
            None => view! { <StatusMessage text="Chargement de votre panier…" /> }.into_any(),
        }}
    }
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Loading,
    Failed,
    Empty,
    Filled,
}

#[component]
fn CartContent() -> impl IntoView {
    let shopper = expect_context::<Shopper>();
    // The cart may have changed in another tab.
    shopper.cart_changed();
    let state = Memo::new(move |_| match shopper.cart.get() {
        Some(cart) if cart.items.is_empty() => State::Empty,
        Some(_) => State::Filled,
        None if shopper.cart_failed.get() => State::Failed,
        None => State::Loading,
    });

    view! {
        {move || match state.get() {
            State::Loading => view! { <StatusMessage text="Chargement de votre panier…" /> }.into_any(),
            State::Failed => {
                view! {
                    <StatusMessage
                        text="Impossible de charger votre panier."
                        retry=move |_| shopper.cart_changed()
                    />
                }
                    .into_any()
            }
            State::Empty => view! { <EmptyCart /> }.into_any(),
            State::Filled => view! { <FilledCart /> }.into_any(),
        }}
    }
}

#[component]
fn EmptyCart() -> impl IntoView {
    view! {
        <div class="container section cart-empty">
            <h1>"Votre panier"</h1>
            <StatusMessage text="Votre panier est vide." />
            <ButtonLink href="/catalogue" style=ButtonStyle::Primary>
                "Voir le catalogue"
                <Icon name="arrow-right" />
            </ButtonLink>
        </div>
    }
}

#[component]
fn FilledCart() -> impl IntoView {
    let shopper = expect_context::<Shopper>();
    let shipping = LocalResource::new(api::shipping::terms);
    let coupon = RwSignal::new(None::<Coupon>);
    let amounts = Memo::new(move |_| {
        let terms = shipping.get().and_then(Result::ok);
        let cart = shopper.cart.get()?;
        let totals = totals(&cart, coupon.get().as_ref(), terms.as_ref())?;
        Some((cart.available_units(), totals))
    });

    // A cart line has no brand: it comes from the product, read once.
    let ids = Memo::new(move |_| {
        shopper.cart.with(|cart| {
            cart.iter()
                .flat_map(|cart| &cart.items)
                .map(|item| item.product_id)
                .collect::<Vec<_>>()
        })
    });
    let brands = RwSignal::new(HashMap::<i64, String>::new());
    let wanted = LocalResource::new(move || {
        let missing: Vec<i64> = ids
            .get()
            .into_iter()
            .filter(|id| !brands.with_untracked(|brands| brands.contains_key(id)))
            .collect();
        join_all(missing.into_iter().map(api::products::find_optional))
    });
    Effect::new(move |_| {
        if let Some(found) = wanted.get() {
            let found = found
                .into_iter()
                .filter_map(|product| product.ok().flatten());
            brands.update(|brands| {
                brands.extend(found.filter_map(|product| Some((product.id, product.brand?))));
            });
        }
    });

    let count = move || {
        shopper
            .cart
            .with(|cart| cart.as_ref().map_or(0, |cart| cart.units()))
    };
    let items_total = move || {
        shopper
            .cart
            .with(|cart| cart.as_ref().map(|cart| format::price(&cart.total)))
    };

    view! {
        <div class="container cart-page">
            <header class="cart-heading">
                <a class="cart-back" href="/catalogue" aria-label="Continuer mes achats">
                    <Icon name="chevron-left" />
                </a>
                <h1>"Votre panier"</h1>
                <p>
                    {move || format::articles(count())}
                    <span class="cart-heading-total">" · " {items_total}</span>
                </p>
            </header>
            <div class="cart-columns">
                <div class="cart-lines">
                    <ShippingProgress amounts=amounts shipping=shipping />
                    <ul>
                        <For
                            each=move || ids.get()
                            key=|id| *id
                            children=move |id| view! { <Line product_id=id brands=brands /> }
                        />
                    </ul>
                    <p class="cart-note">
                        <Icon name="clock" />
                        "Les articles ne sont réservés qu'une fois la commande passée."
                    </p>
                </div>
                <CartSuggestions ids=ids />
                <Summary amounts=amounts coupon=coupon />
            </div>
        </div>
    }
}
