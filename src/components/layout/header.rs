use leptos::prelude::*;

use super::{
    account::Account, cart_link::CartLink, delivery_place::DeliveryPlace, logo::Logo,
    search_bar::SearchBar,
};

#[component]
pub fn Header() -> impl IntoView {
    view! {
        <header class="header">
            <div class="container header-row">
                <Logo />
                <SearchBar />
                <DeliveryPlace />
                <Account />
                <CartLink />
            </div>
        </header>
    }
}
