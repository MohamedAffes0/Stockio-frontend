//! `/admin/livreurs`: the carriers and how busy they are.

mod filters;
mod table;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use self::{filters::Filters, table::CarrierTable};
use super::admin_gate::AdminGate;
use crate::{
    api::{self, Remote},
    data::admin::carriers::{CarrierCounts, CarrierRow, Filter, Vehicle},
};

#[component]
pub fn AdminCarriersPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Carriers />
        </AdminGate>
    }
}

/// What the admin typed and chose; the vehicle comes from the address.
#[derive(Clone, Copy)]
struct Choices {
    vehicle: Memo<Option<Vehicle>>,
    zone: RwSignal<Option<String>>,
    search: RwSignal<String>,
}

impl Choices {
    fn new() -> Self {
        let query = use_query_map();
        let vehicle = Memo::new(move |_| {
            query.with(|query| {
                query
                    .get("vehicule")
                    .and_then(|slug| Vehicle::from_slug(&slug))
            })
        });
        Self {
            vehicle,
            zone: RwSignal::new(None),
            search: RwSignal::new(String::new()),
        }
    }

    fn filter(self) -> Filter {
        Filter {
            vehicle: self.vehicle.get(),
            zone: self.zone.get(),
            search: self.search.get(),
        }
    }
}

#[component]
fn Carriers() -> impl IntoView {
    let choices = Choices::new();
    let list = LocalResource::new(move || api::admin::carriers::list(choices.filter()));
    let counts = LocalResource::new(api::admin::carriers::counts);

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Livreurs"</h1>
                    <p class="admin-page-summary">{move || summary(counts)}</p>
                </div>
                <a class="button button-primary" href="/admin/livreurs/nouveau">
                    "Ajouter un livreur"
                </a>
            </header>
            <Filters choices=choices counts=counts />
            {results(list)}
        </div>
    }
}

/// `40 livreurs`, nothing until the counts are loaded.
fn summary(counts: Remote<CarrierCounts>) -> String {
    counts
        .get()
        .and_then(Result::ok)
        .map(|counts| counts.summary())
        .unwrap_or_default()
}

fn results(list: Remote<Vec<CarrierRow>>) -> impl IntoView {
    move || match list.get() {
        None => view! { <p class="card-note">"Chargement des livreurs…"</p> }.into_any(),
        Some(Err(_)) => {
            view! { <p class="card-note" role="alert">"Livreurs indisponibles."</p> }.into_any()
        }
        Some(Ok(list)) if list.is_empty() => {
            view! { <p class="card card-note">"Aucun livreur ne correspond."</p> }.into_any()
        }
        Some(Ok(list)) => view! { <CarrierTable items=list /> }.into_any(),
    }
}
