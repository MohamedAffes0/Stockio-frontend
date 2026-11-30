//! `/admin/ciblage`: the clients a coupon would bring back.

mod labels;
mod state;
mod table;

use leptos::prelude::*;

use self::{state::Page, table::Ranking};
use super::admin_gate::AdminGate;
use crate::{
    api,
    components::ui::icon::Icon,
    data::targeting::{Offer, eligible},
};

#[component]
pub fn AdminTargetingPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Targeting />
        </AdminGate>
    }
}

#[component]
fn Targeting() -> impl IntoView {
    let page = Page::new();
    let scores = LocalResource::new(|| api::targeting::candidates(Offer::default()));
    let ranked = Memo::new(move |_| {
        let scores = scores.get()?.ok()?;
        Some(eligible(scores.items))
    });

    view! {
        <div class="admin-page">
            <header>
                <h1>"Ciblage des coupons"</h1>
                <p class="card-note">
                    "Modèle M5 · trouver les clients pour qui un coupon change vraiment la décision d'achat"
                </p>
            </header>
            <div class="targeting-why">
                <Icon name="sparkle" />
                <div>
                    <h2>"Pourquoi pas simplement les meilleurs clients ?"</h2>
                    <p>
                        "Un client fidèle commande même sans coupon. Le modèle compare, pour chaque client, la probabilité d'achat avec et sans coupon, et classe par différence (l'« uplift »). Il a appris sur des campagnes mensuelles distribuées au hasard."
                    </p>
                </div>
            </div>
            <div class="targeting">
                <section class="targeting-ranking" aria-labelledby="ranking-title">
                    <header>
                        <h2 id="ranking-title">"Clients les plus réceptifs"</h2>
                        <p>
                            {move || {
                                let scores = scores.get()?.ok()?;
                                Some(format!("modèle {}", scores.model_version))
                            }}
                        </p>
                    </header>
                    {move || match scores.get() {
                        None => {
                            view! { <p class="card-note">"Calcul du classement…"</p> }.into_any()
                        }
                        Some(Err(_)) => {
                            view! {
                                <p class="card card-note" role="alert">
                                    "Le service de ciblage ne répond pas. Réessayez dans un instant."
                                </p>
                            }
                                .into_any()
                        }
                        Some(Ok(_)) => view! { <Ranking page=page ranked=ranked /> }.into_any(),
                    }}
                </section>
            </div>
        </div>
    }
}
