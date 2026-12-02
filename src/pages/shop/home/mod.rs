//! The home page, one file per section.

mod categories;
mod current_delivery;
mod hero;
mod my_coupon;
mod promotions;
mod recommendations;
mod trust;

use leptos::prelude::*;

use self::{
    categories::CategoriesSection, current_delivery::CurrentDelivery, hero::Hero,
    my_coupon::MyCoupon, promotions::PromotionsSection, recommendations::RecommendationsSection,
    trust::TrustSection,
};
use crate::{api, data::session::Session};

/// Products shown by each section.
const SUGGESTIONS: usize = 8;
const PROMOTIONS: usize = 4;

#[component]
pub fn HomePage() -> impl IntoView {
    let session = expect_context::<Session>();
    // Coupons, orders and personal suggestions belong to client accounts.
    let is_client =
        Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "client"));

    let product_count = LocalResource::new(api::shop::catalog::product_count);
    let promotions = LocalResource::new(|| api::shop::promotions::products(PROMOTIONS));
    // Reloaded on login and logout.
    let recommendations = LocalResource::new(move || {
        api::shop::recommendations::suggestions(SUGGESTIONS, is_client.get())
    });

    view! {
        <Hero product_count=product_count recommendations=recommendations />
        {move || is_client.get().then(|| view! { <CurrentDelivery /> })}
        <CategoriesSection />
        <RecommendationsSection recommendations=recommendations />
        {move || is_client.get().then(|| view! { <MyCoupon /> })}
        <PromotionsSection promotions=promotions />
        <TrustSection />
    }
}
