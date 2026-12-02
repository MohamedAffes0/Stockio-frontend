//! Beside the form: what the ML service says, the promotion and the ratings.

mod alert;
mod demand;

use leptos::prelude::*;

use self::{alert::AlertCard, demand::DemandCard};
use super::state::Sheet;
use crate::{
    api,
    data::{admin::product_sheet::ProductSheet, models::Reviews},
    format,
};

#[component]
pub fn Aside(sheet: Sheet, id: i64) -> impl IntoView {
    let forecast = LocalResource::new(move || api::admin::forecasts::curve(id));
    let reviews = LocalResource::new(move || api::shop::reviews::list(id, true));

    view! {
        <aside class="product-aside" aria-label="Suivi du produit">
            <AlertCard sheet=sheet id=id forecast=forecast />
            <DemandCard sheet=sheet id=id forecast=forecast />
            <section class="card sheet-card" aria-labelledby="sheet-promotion">
                <h2 id="sheet-promotion">"Promotion"</h2>
                <p class="sheet-note">{move || sheet.saved.get().map(|p| promotion(&p))}</p>
                <a class="button button-outline" href=format!("/admin/promotions/nouveau?produit={id}")>
                    "Créer une promotion"
                </a>
            </section>
            <section class="card sheet-card" aria-labelledby="sheet-reviews">
                <h2 id="sheet-reviews">"Avis clients"</h2>
                <p class="sheet-rating">
                    <span>"Note moyenne"</span>
                    <strong>
                        {move || match reviews.get() {
                            None => "…".to_owned(),
                            Some(Err(_)) => "Indisponible".to_owned(),
                            Some(Ok(reviews)) => rating(&reviews),
                        }}
                    </strong>
                </p>
            </section>
        </aside>
    }
}

/// The running promotion, with the price it gives.
fn promotion(product: &ProductSheet) -> String {
    let running = product
        .promo_percent
        .as_deref()
        .zip(product.promo_price.as_deref());
    let Some((percent, price)) = running else {
        return "Aucune promotion en cours pour ce produit.".to_owned();
    };
    let until = product
        .promo_ends_at
        .as_deref()
        .and_then(format::tunisian_day)
        .map_or_else(String::new, |day| format!(" jusqu'au {day}"));
    format!(
        "−{} : {}{until}.",
        format::percent(percent),
        format::price(price)
    )
}

/// `4,8 · 312 notes`
fn rating(reviews: &Reviews) -> String {
    let Some(average) = reviews.average else {
        return "Aucune note".to_owned();
    };
    let average = format!("{average:.1}").replace('.', ",");
    let notes = if reviews.total < 2 { "note" } else { "notes" };
    format!(
        "{average} · {} {notes}",
        format::order_number(reviews.total.into())
    )
}
