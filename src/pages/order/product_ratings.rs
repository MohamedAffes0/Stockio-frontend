//! Rating each product received.

use leptos::prelude::*;
use leptos_router::components::A;

use super::items::{Thumbnail, line_price};
use crate::{
    api::{self, save::SaveError},
    components::ui::{form_notice::FormNotice, star_buttons::StarButtons},
    data::{saving::Saving, shop::order::OrderLine},
};

fn refused(status: u16) -> Option<&'static str> {
    (status == 403).then_some("Vous pourrez noter ce produit après l'avoir reçu.")
}

#[component]
pub fn ProductRatings(items: Vec<OrderLine>) -> impl IntoView {
    view! {
        <section class="order-product-ratings" aria-labelledby="product-ratings-title">
            <h2 id="product-ratings-title">"Notez vos produits"</h2>
            <p>
                "Votre note s'affiche sur la fiche produit. Seuls les clients livrés peuvent noter."
            </p>
            <ul>
                {items
                    .into_iter()
                    .map(|line| view! { <Product line=line /> })
                    .collect_view()}
            </ul>
        </section>
    }
}

#[component]
fn Product(line: OrderLine) -> impl IntoView {
    let id = line.product_id;
    let summary = match line_price(&line) {
        Some(price) => format!("× {} · {price}", line.quantity),
        None => format!("× {}", line.quantity),
    };
    let saving = Saving::new();
    // The rating already given is that of the connected client.
    let reviews = LocalResource::new(move || api::shop::reviews::list(id, true));
    // Just saved, shown without reading the ratings again.
    let saved = RwSignal::new(None::<u8>);
    let current = Signal::derive(move || saved.get().or_else(|| reviews.get()?.ok()?.own_rating));
    let rate = move |rating: u8| {
        let task = async move {
            api::shop::reviews::rate(id, rating).await?;
            saved.try_set(Some(rating));
            Ok::<(), SaveError>(())
        };
        saving.run(task, "Votre note est enregistrée.", refused);
    };
    let failed = move || matches!(saving.notice.get(), Some(Err(_)));
    let label = format!("Note de {}", line.name);

    view! {
        <li class="order-box">
            <Thumbnail product_id=id />
            <div>
                <A href=format!("/produits/{id}")>{line.name}</A>
                <small>{summary}</small>
                <div class="order-product-stars">
                    <StarButtons current=current disabled=saving.sending on_choose=rate label=label />
                    <span role="status">{move || current.get().map(|_| "Noté")}</span>
                </div>
                <Show when=failed>
                    <FormNotice notice=saving.notice />
                </Show>
            </div>
        </li>
    }
}
