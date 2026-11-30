use leptos::prelude::*;

use crate::{
    components::ui::icon::Icon,
    data::{session::Session, shop::shopper::Shopper},
    format,
};

/// The cart with its units and amount; a visitor is sent to the login. Other
/// accounts have no cart. Small screens use the tab bar instead.
#[component]
pub fn CartLink() -> impl IntoView {
    let session = expect_context::<Session>();
    let shopper = expect_context::<Shopper>();

    move || {
        let user = session.user.get();
        if user.as_ref().is_some_and(|user| user.role != "client") {
            return None;
        }
        let href = if user.is_some() {
            "/panier"
        } else {
            "/connexion"
        };
        let cart = move || shopper.cart.get();
        let units = move || cart().map_or(0, |cart| cart.units());
        let label = move || match units() {
            0 => "Panier".to_owned(),
            1 => "Panier, 1 article".to_owned(),
            units => format!("Panier, {units} articles"),
        };
        Some(view! {
            <a class="header-cart" href=href aria-label=label>
                <span class="header-cart-icon">
                    <Icon name="shopping-bag" />
                    {move || { (units() > 0).then(|| view! { <span class="header-cart-units">{units()}</span> }) }}
                </span>
                <span class="header-cart-total">
                    {move || cart().map_or_else(|| "Panier".to_owned(), |cart| format::price(&cart.total))}
                </span>
            </a>
        })
    }
}
