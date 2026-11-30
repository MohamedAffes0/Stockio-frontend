//! "Vous aimerez aussi": the suggestions of the ML service.

use leptos::prelude::*;

use crate::{
    api,
    components::{
        product::product_card::ProductCard,
        ui::{icon::Icon, section_header::SectionHeader},
    },
    data::session::Session,
};

const COUNT: usize = 4;

/// Hidden without any suggestion: the page does not depend on it.
#[component]
pub fn Suggestions(except: i64) -> impl IntoView {
    let session = expect_context::<Session>();
    let is_client =
        Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "client"));
    // One more, in case the product of the page is among them.
    let suggestions = LocalResource::new(move || {
        api::shop::recommendations::suggestions(COUNT + 1, is_client.get())
    });

    move || {
        let mut items = suggestions.get()?.ok()?;
        items.retain(|item| item.product.id != except);
        items.truncate(COUNT);
        if items.is_empty() {
            return None;
        }
        let personal = is_client.get();
        let subtitle = if personal {
            "Suggestions personnalisées d'après vos achats."
        } else {
            "Les produits appréciés en ce moment."
        };

        Some(view! {
            <div class="band">
                <section class="container section" aria-labelledby="suggestions-heading">
                    <p class="ai-badge">
                        <Icon name="sparkle" />
                        "Sélection IA"
                    </p>
                    <SectionHeader id="suggestions-heading" title="Vous aimerez aussi" subtitle=subtitle />
                    <ul class="product-grid">
                        {items
                            .into_iter()
                            .map(|item| {
                                let reason = match item.already_bought {
                                    true => Some("Déjà acheté"),
                                    false => personal.then_some("Sélectionné pour vous"),
                                }
                                .map(str::to_owned);
                                view! {
                                    <li>
                                        <ProductCard product=item.product reason=reason />
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </section>
            </div>
        })
    }
}
