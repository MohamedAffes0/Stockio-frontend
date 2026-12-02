//! One radio button per carrier, those of the zone first.

use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::admin::assignment::Carrier};

fn choice(carrier: Carrier, chosen: RwSignal<Option<i64>>) -> impl IntoView {
    let id = carrier.user_id;
    let summary = carrier.summary();

    view! {
        <label class="carrier-choice">
            <input
                type="radio"
                name="carrier"
                prop:checked=move || chosen.get() == Some(id)
                on:change=move |_| chosen.set(Some(id))
            />
            <Icon name="truck" />
            <span>
                <strong>{carrier.company_name}</strong>
                <small>{summary}</small>
            </span>
        </label>
    }
}

#[component]
pub fn Carriers(
    near: Vec<Carrier>,
    others: Vec<Carrier>,
    chosen: RwSignal<Option<i64>>,
) -> impl IntoView {
    // Without anyone in the zone, the others are all there is to offer.
    let alone = near.is_empty();
    let more = RwSignal::new(alone);
    let expandable = !alone && !others.is_empty();
    let others = StoredValue::new(others);

    view! {
        <fieldset class="carrier-list">
            <legend class="eyebrow">"Livreurs de la zone"</legend>
            {alone.then(|| view! { <p class="card-note">"Aucun livreur dans cette zone."</p> })}
            {near.into_iter().map(|carrier| choice(carrier, chosen)).collect_view()}
            {move || {
                more.get()
                    .then(|| {
                        others
                            .get_value()
                            .into_iter()
                            .map(|carrier| choice(carrier, chosen))
                            .collect_view()
                    })
            }}
        </fieldset>
        {expandable
            .then(|| {
                view! {
                    <button
                        type="button"
                        class="carrier-more"
                        aria-expanded=move || more.get().to_string()
                        on:click=move |_| more.update(|more| *more = !*more)
                    >
                        {move || {
                            if more.get() {
                                "Masquer les autres zones"
                            } else {
                                "Voir les autres zones"
                            }
                        }}
                    </button>
                }
            })}
    }
}
