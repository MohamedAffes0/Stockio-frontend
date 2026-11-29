//! The quantity to order.

use leptos::prelude::*;

use super::labels;
use crate::{components::ui::icon::Icon, data::alert::ProductSubject, format::order_number};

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
pub fn StockOrder(product: ProductSubject) -> impl IntoView {
    // Nothing to order once the stock lasts the supplier delay.
    let Some(units) = product.suggested_quantity else {
        return view! {
            <p class="alert-advice">"Le stock couvre maintenant le délai fournisseur."</p>
        }
        .into_any();
    };
    let amount = order_number(units);

    view! {
        <div class="alert-advice">
            <p>
                <Icon name="sparkle" />
                <strong>"Quantité conseillée : " {amount} " u."</strong>
            </p>
            <p>{explain(&product)}</p>
        </div>
    }
    .into_any()
}
