//! What is delivered: distance, promise, payment and the amount to collect.

use leptos::prelude::*;

use crate::{components::ui::icon::Icon, data::carrier_tour::Stop};

#[component]
pub fn ParcelSection(stop: Stop, now: String, late: bool) -> impl IntoView {
    view! {
        <section aria-labelledby="delivery-parcel">
            <h2 id="delivery-parcel" class="delivery-label">"Colis"</h2>
            <dl class="delivery-card delivery-rows">
                {stop
                    .km_text()
                    .map(|km| {
                        view! {
                            <div>
                                <dt>"Distance"</dt>
                                <dd>{format!("{km} depuis le dépôt")}</dd>
                            </div>
                        }
                    })}
                <div>
                    <dt>"Promise"</dt>
                    <dd class:late=late>{stop.deadline_text(&now)}</dd>
                </div>
                <div>
                    <dt>"Paiement"</dt>
                    <dd>{stop.payment_text()}</dd>
                </div>
            </dl>
            {stop
                .collect()
                .map(|due| {
                    view! {
                        <div class="delivery-collect">
                            <Icon name="banknote" />
                            <div>
                                <p>"À encaisser"</p>
                                <strong>{due}</strong>
                            </div>
                        </div>
                    }
                })}
        </section>
    }
}
