//! Carrier, promised date and distance of a new delivery.

use leptos::{ev::SubmitEvent, prelude::*};
use leptos_router::{NavigateOptions, hooks::use_navigate};

use super::{Page, carriers::Carriers};
use crate::{
    api::{self, Remote},
    components::ui::icon::Icon,
    data::admin::assignment::{self, Carrier},
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        409 => Some("Cette commande n'est plus à affecter."),
        422 => Some("Vérifiez la date promise et la distance."),
        _ => None,
    }
}

#[component]
pub fn AssignForm(
    page: Page,
    order_id: i64,
    governorate: String,
    carriers: Remote<Vec<Carrier>>,
) -> impl IntoView {
    let carrier = RwSignal::new(None);
    let promised = RwSignal::new(String::new());
    let distance = RwSignal::new(String::new());
    let navigate = use_navigate();

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let read = assignment::assignment(
            order_id,
            carrier.get_untracked(),
            &promised.get_untracked(),
            &distance.get_untracked(),
        );
        let body = match read {
            Ok(body) => body,
            Err(wrong) => return page.saving.notice.set(Some(Err(wrong))),
        };
        let navigate = navigate.clone();
        let task = async move {
            api::admin::deliveries::assign(&body).await?;
            // The panel then offers the next order.
            let options = NavigateOptions {
                replace: true,
                scroll: false,
                ..NavigateOptions::default()
            };
            navigate(&page.tab.get_untracked().address(None), options);
            page.reload();
            Ok(())
        };
        page.saving.run(task, "Livreur affecté.", refused);
    };
    let choices = move || match carriers.get() {
        None => view! { <p class="card-note">"Chargement des livreurs…"</p> }.into_any(),
        Some(Err(_)) => view! { <p class="card-note">"Livreurs indisponibles."</p> }.into_any(),
        Some(Ok(all)) => {
            let (near, others) = assignment::by_zone(all, &governorate);
            // The least busy of the zone is proposed.
            carrier.set(near.first().map(|carrier| carrier.user_id));
            view! { <Carriers near=near others=others chosen=carrier /> }.into_any()
        }
    };

    view! {
        <form class="assign-form" novalidate on:submit=submit>
            {choices}
            <div class="assign-fields">
                <label>
                    "Promise le"
                    <input type="datetime-local" required bind:value=promised />
                </label>
                <label>
                    "Distance (km)"
                    <input type="text" inputmode="decimal" placeholder="11,4" bind:value=distance />
                </label>
            </div>
            <p class="assign-note">
                <Icon name="sparkle" />
                "Le risque de retard est estimé au départ du livreur."
            </p>
            <button type="submit" class="button button-primary" disabled=page.saving.sending>
                "Affecter le livreur"
            </button>
        </form>
    }
}
