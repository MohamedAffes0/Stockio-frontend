//! The home page, one file per section.

mod categories;
mod hero;
mod promotions;
mod recommendations;
mod trust;

use leptos::prelude::*;

use self::{
    categories::CategoriesSection, hero::Hero, promotions::PromotionsSection,
    recommendations::RecommendationsSection, trust::TrustSection,
};
use crate::api;

/// Products shown by each section.
const SUGGESTIONS: usize = 8;
const PROMOTIONS: usize = 4;

#[component]
pub fn HomePage() -> impl IntoView {
    let product_count = LocalResource::new(api::catalog::product_count);
    let promotions = LocalResource::new(|| api::promotions::products(PROMOTIONS));
    let recommendations = LocalResource::new(|| api::recommendations::suggestions(SUGGESTIONS));

    view! {
        <Hero product_count=product_count recommendations=recommendations />
        <CategoriesSection />
        <RecommendationsSection recommendations=recommendations />
        <PromotionsSection promotions=promotions />
        <TrustSection />
    }
}
