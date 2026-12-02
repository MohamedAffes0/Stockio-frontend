//! `/livreur/livraison/:id`: everything a carrier needs to make one delivery.

use leptos::prelude::*;
use leptos_router::{
    components::A,
    hooks::{use_navigate, use_params_map},
};

use crate::{
    api,
    components::ui::{icon::Icon, status_message::StatusMessage},
    data::carrier_tour::Stop,
    format,
    pages::carrier::{
        progress::ProgressButton,
        reason::{Kind, ReasonButton, ReasonSheet},
    },
};

#[component]
pub fn CarrierDeliveryPage() -> impl IntoView {
    let params = use_params_map();
    let id = Memo::new(move |_| {
        params
            .read()
            .get("id")
            .and_then(|id| id.parse::<i64>().ok())
    });
    let found = LocalResource::new(move || async move {
        match id.get() {
            Some(id) => api::user::tour::one(id).await,
            None => Ok(None),
        }
    });

    view! {
        {move || match found.get() {
            None => view! { <StatusMessage text="Chargement de la livraison…" /> }.into_any(),
            Some(Err(_)) => {
                view! {
                    <StatusMessage
                        text="Impossible de charger la livraison."
                        retry=move |_| found.refetch()
                    />
                }
                    .into_any()
            }
            Some(Ok(None)) => {
                view! {
                    <div class="container delivery-missing">
                        <StatusMessage text="Cette livraison n'existe pas." />
                        <A href="/livreur" attr:class="button button-outline">"Retour à la tournée"</A>
                    </div>
                }
                    .into_any()
            }
            Some(Ok(Some(stop))) => view! { <Detail stop=stop found=found /> }.into_any(),
        }}
    }
}

type Found = LocalResource<Result<Option<Stop>, api::ApiError>>;

/// The banner under the title: how the time stands.
fn banner(stop: &Stop, now: &str) -> (bool, String) {
    if stop.ended() {
        return (false, stop.time_text().map_or_else(String::new, capital));
    }
    let promised = stop.time_text().unwrap_or_default();
    match stop.late_by(now) {
        Some(late) => (true, format!("Promise {promised} · en retard de {late}")),
        None => (false, format!("Promise {promised}")),
    }
}

fn capital(mut text: String) -> String {
    text[..1].make_ascii_uppercase();
    text
}

#[component]
fn Detail(stop: Stop, found: Found) -> impl IntoView {
    let now = String::from(js_sys::Date::new_0().to_iso_string());
    let (late_banner, banner_text) = banner(&stop, &now);
    let late = stop.late(&now);
    let navigate = use_navigate();
    let finished = Callback::new(move |status: &'static str| {
        if status == "in_transit" {
            found.refetch();
        } else {
            navigate("/livreur", Default::default());
        }
    });
    let failing = RwSignal::new(false);
    let explaining = RwSignal::new(false);
    // A late delivery cannot end without saying why.
    let late_end = late && stop.started();
    let phone = stop.delivery_phone.clone();
    let place = stop
        .delivery_address
        .clone()
        .unwrap_or_else(|| "Adresse inconnue".to_owned());

    view! {
        <header class="delivery-head">
            <div class="container">
                <A href="/livreur" attr:class="delivery-back" attr:aria-label="Retour à la tournée">
                    <Icon name="chevron-left" />
                </A>
                <div>
                    <h1>{format!("Livraison n° {}", format::order_number(stop.id))}</h1>
                    <p>{stop.order_text()}</p>
                </div>
            </div>
        </header>
        <p class="delivery-banner" class:late=late_banner>
            <span class="container">
                <Icon name="clock" />
                {banner_text}
            </span>
        </p>
        <div class="container delivery-body">
            <section aria-labelledby="delivery-client">
                <h2 id="delivery-client" class="delivery-label">"Client"</h2>
                <div class="delivery-card delivery-client">
                    <span class="delivery-avatar" aria-hidden="true">
                        {format::initials(&stop.client_name)}
                    </span>
                    <div>
                        <h3>{stop.client_name.clone()}</h3>
                        <p>{phone.clone()}</p>
                    </div>
                    {phone
                        .map(|phone| {
                            view! {
                                <a
                                    class="delivery-call"
                                    href=format!("tel:{}", phone.replace(' ', ""))
                                    aria-label="Appeler le client"
                                >
                                    <Icon name="headphones" />
                                </a>
                            }
                        })}
                </div>
                <div class="delivery-card delivery-place">
                    <Icon name="map-pin" />
                    <div>
                        <h3>{place}</h3>
                        <p>{format!("Gouvernorat de {}", stop.governorate)}</p>
                    </div>
                </div>
            </section>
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
        </div>
        {(!stop.ended())
            .then(|| {
                view! {
                    <div class="delivery-action">
                        <div class="container">
                            {if late_end {
                                view! {
                                    <ReasonButton
                                        open=explaining
                                        label="Terminer la livraison"
                                        kind=Kind::Late
                                    />
                                }
                                    .into_any()
                            } else {
                                view! {
                                    <ProgressButton id=stop.id started=stop.started() done=finished />
                                }
                                    .into_any()
                            }}
                            {stop
                                .started()
                                .then(|| {
                                    view! {
                                        <ReasonButton
                                            open=failing
                                            label="Échec de la livraison"
                                            kind=Kind::Failure
                                        />
                                    }
                                })}
                        </div>
                    </div>
                }
            })}
        {stop
            .started()
            .then(|| {
                view! {
                    <ReasonSheet open=failing id=stop.id kind=Kind::Failure done=finished />
                    <ReasonSheet open=explaining id=stop.id kind=Kind::Late done=finished />
                }
            })}
    }
}
