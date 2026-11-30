//! Top of the account page: who is connected, and a client's figures.

use leptos::prelude::*;

use crate::{
    api::{self, Remote},
    data::session::Session,
    format,
};

/// `governorate` is the one of the client profile, once read.
#[component]
pub fn AccountSummary(is_client: bool, governorate: RwSignal<Option<String>>) -> impl IntoView {
    let session = expect_context::<Session>();
    let name = move || session.user.get().map(|user| user.full_name);
    let contact = move || {
        session.user.get().map(|user| match user.phone {
            Some(phone) => format!("{} · {phone}", user.email),
            None => user.email,
        })
    };

    view! {
        <div class="account-summary">
            <div class="container account-column">
                <h1>"Mon compte"</h1>
                <div class="account-identity">
                    <span class="account-avatar" aria-hidden="true">
                        {move || name().map(|name| format::initials(&name))}
                    </span>
                    <div>
                        <p class="account-name">{name}</p>
                        <p class="account-contact">{contact}</p>
                    </div>
                </div>
                {is_client.then(|| view! { <Figures governorate=governorate /> })}
            </div>
        </div>
    }
}

#[component]
fn Figures(governorate: RwSignal<Option<String>>) -> impl IntoView {
    let orders = LocalResource::new(api::shop::account::order_count);
    let coupons = LocalResource::new(api::shop::account::coupon_count);

    view! {
        <ul class="account-figures">
            <li>
                <Count count=orders href="/commandes" one="commande" many="commandes" />
            </li>
            <li>
                <Count count=coupons href="/coupons" one="coupon" many="coupons" />
            </li>
            <li>
                <div>
                    <strong>{move || governorate.get().unwrap_or_else(|| "—".to_owned())}</strong>
                    <span>"gouvernorat"</span>
                </div>
            </li>
        </ul>
    }
}

/// A dash while loading, and if the number could not be read.
#[component]
fn Count(
    count: Remote<u64>,
    href: &'static str,
    one: &'static str,
    many: &'static str,
) -> impl IntoView {
    let value = move || count.get().and_then(Result::ok);

    view! {
        <a href=href>
            <strong>{move || value().map_or_else(|| "—".to_owned(), |n| n.to_string())}</strong>
            // In French, zero is singular.
            <span>{move || if value().is_some_and(|n| n < 2) { one } else { many }}</span>
        </a>
    }
}
