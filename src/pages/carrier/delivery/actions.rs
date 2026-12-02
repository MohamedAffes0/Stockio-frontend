//! The buttons at the bottom, and the sheets they open.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::Found;
use crate::{
    data::carrier_tour::Stop,
    pages::carrier::{
        progress::ProgressButton,
        reason::{Kind, ReasonButton, ReasonSheet},
    },
};

/// Nothing once the delivery is over. A late one cannot end without saying why.
#[component]
pub fn Actions(stop: Stop, late: bool, found: Found) -> impl IntoView {
    if stop.ended() {
        return ().into_any();
    }
    let (id, started) = (stop.id, stop.started());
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

    view! {
        <div class="delivery-action">
            <div class="container">
                {if late && started {
                    view! {
                        <ReasonButton
                            open=explaining
                            label="Terminer la livraison"
                            kind=Kind::Late
                        />
                    }
                        .into_any()
                } else {
                    view! { <ProgressButton id=id started=started done=finished /> }.into_any()
                }}
                {started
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
        // Outside the sticky bar, which would keep them under the tab bar.
        {started
            .then(|| {
                view! {
                    <ReasonSheet open=failing id=id kind=Kind::Failure done=finished />
                    <ReasonSheet open=explaining id=id kind=Kind::Late done=finished />
                }
            })}
    }
    .into_any()
}
