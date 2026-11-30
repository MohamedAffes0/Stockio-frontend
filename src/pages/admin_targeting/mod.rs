//! `/admin/ciblage`: the clients a coupon would bring back, and their campaign.

mod create;
mod form;
mod labels;
mod state;
mod table;

use leptos::prelude::*;

use self::{form::CampaignForm, state::Page, table::Ranking};
use super::admin_gate::AdminGate;
use crate::{api, components::ui::icon::Icon, data::admin::targeting::eligible};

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
    let scores = LocalResource::new(move || {
        page.track();
        let offer = page.offer.get();
        // The offer is kept with its scores, to know when they are outdated.
        async move { (offer, api::admin::targeting::candidates(offer).await) }
    });
    let ranked = Memo::new(move |_| {
        let (_, scores) = scores.get()?;
        scores.ok().map(|scores| eligible(scores.items))
    });
    let current = Memo::new(move |_| {
        scores
            .get()
            .is_some_and(|(offer, scores)| offer == page.offer.get() && scores.is_ok())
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
            <p class="admin-notice" role="status">
                {move || page.notice.get()}
            </p>
            <div class="targeting">
                <CampaignForm page=page ranked=ranked current=current />
                <section class="targeting-ranking" aria-labelledby="ranking-title">
                    <header>
                        <h2 id="ranking-title">"Clients les plus réceptifs"</h2>
                        <p>
                            {move || {
                                let (_, scores) = scores.get()?;
                                Some(format!("modèle {}", scores.ok()?.model_version))
                            }}
                        </p>
                    </header>
                    {move || match scores.get() {
                        None => {
                            view! { <p class="card-note">"Calcul du classement…"</p> }.into_any()
                        }
                        Some((_, Err(_))) => {
                            view! {
                                <p class="card card-note" role="alert">
                                    "Le service de ciblage ne répond pas. Réessayez dans un instant."
                                </p>
                            }
                                .into_any()
                        }
                        Some((_, Ok(scores))) => {
                            view! {
                                <Show when=move || !current.get()>
                                    <p class="card-note" role="status">"Calcul du classement…"</p>
                                </Show>
                                {(!scores.known_offer)
                                    .then(|| {
                                        view! {
                                            <p class="targeting-warning">
                                                "Offre jamais vue à l'entraînement (hors 5 à 50 % et 200 TND au plus) : les scores sont seulement indicatifs."
                                            </p>
                                        }
                                    })}
                                <Ranking page=page ranked=ranked />
                            }
                                .into_any()
                        }
                    }}
                </section>
            </div>
        </div>
    }
}
