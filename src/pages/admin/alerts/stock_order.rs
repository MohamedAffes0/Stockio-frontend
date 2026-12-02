//! The quantity to order, and its reception in the stock.

use leptos::{prelude::*, task::spawn_local};

use super::{labels, state::Page};
use crate::{
    api::{self, admin::alerts::SaveError},
    components::ui::icon::Icon,
    data::admin::alert::ProductSubject,
    format::order_number,
};

/// Days of demand ordered on top of the supplier delay, as the backend does.
const BUFFER_DAYS: i16 = 14;

fn explain(product: &ProductSubject) -> String {
    match product.mean_daily.filter(|mean| *mean > 0.0) {
        Some(mean) => format!(
            "(délai {} j + {BUFFER_DAYS} j de sécurité) × {} u./j − {} u. en stock",
            product.supplier_lead_days,
            labels::quantity(mean),
            product.stock_quantity
        ),
        None => "Aucune demande prévue : au moins le seuil de réapprovisionnement.".to_owned(),
    }
}

#[component]
pub fn StockOrder(page: Page, product_id: i64, product: ProductSubject) -> impl IntoView {
    // Nothing to order once the stock lasts the supplier delay.
    let Some(units) = product.suggested_quantity else {
        return view! {
            <p class="alert-advice">"Le stock couvre maintenant le délai fournisseur."</p>
        }
        .into_any();
    };
    let amount = order_number(units);
    // The stock changes only on a second click.
    let confirming = RwSignal::new(false);
    let sending = RwSignal::new(false);

    let receive = move |_| {
        if !confirming.get() {
            confirming.set(true);
            return;
        }
        sending.set(true);
        spawn_local(async move {
            match api::admin::stock::add(product_id, units).await {
                Ok(()) => {
                    page.say("Stock mis à jour. L'alerte se fermera au prochain recalcul.");
                    page.reload();
                }
                Err(error) => {
                    page.say(match error {
                        SaveError::SignedOut => "Votre session a expiré.",
                        _ => "Le stock n'a pas pu être modifié.",
                    });
                    sending.try_set(false);
                }
            }
        });
    };
    let label = amount.clone();

    view! {
        <div class="alert-advice">
            <p>
                <Icon name="sparkle" />
                <strong>"Quantité conseillée : " {amount} " u."</strong>
            </p>
            <p>{explain(&product)}</p>
        </div>
        <button
            type="button"
            class="button button-primary"
            disabled=sending
            on:click=receive
        >
            {move || {
                if confirming.get() {
                    format!("Confirmer la réception de {label} u.")
                } else {
                    format!("Ajouter {label} u. au stock")
                }
            }}
        </button>
    }
    .into_any()
}
