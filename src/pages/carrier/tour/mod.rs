//! `/livreur`: the tour of the day, what is left to deliver and what is done.

mod card;

use leptos::prelude::*;

use self::card::StopCard;
use crate::{
    api,
    components::ui::{icon::Icon, status_message::StatusMessage},
    data::{
        carrier_tour::{Stop, today_title, totals},
        day::Day,
        session::Session,
    },
    format,
};

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Todo,
    Done,
}

/// The tour: deliveries to make, and those ended today.
async fn load() -> Result<(Vec<Stop>, Vec<Stop>), api::ApiError> {
    let today = Day::today().iso();
    let (todo, ended) = api::user::tour::load().await?;
    let done = ended
        .into_iter()
        .filter(|stop| stop.ended_on(&today))
        .collect();
    Ok((todo, done))
}

#[component]
pub fn CarrierTourPage() -> impl IntoView {
    let session = expect_context::<Session>();
    let tab = RwSignal::new(Tab::Todo);
    let tour = LocalResource::new(load);
    let first_name = move || {
        session.user.with(|user| {
            user.as_ref()
                .and_then(|user| user.full_name.split_whitespace().next().map(str::to_owned))
        })
    };

    view! {
        <header class="tour-head">
            <div class="container">
                <p class="tour-date">{today_title(Day::today())}</p>
                <h1>
                    "Bonjour" {move || first_name().map(|name| format!(", {name}"))}
                </h1>
                {move || {
                    tour.get()
                        .and_then(Result::ok)
                        .map(|(todo, done)| {
                            let sums = totals(&todo, &done);
                            view! {
                                <dl class="tour-figures">
                                    <div>
                                        <dd>{format!("{} / {}", sums.done, sums.all)}</dd>
                                        <dt>"terminées"</dt>
                                    </div>
                                    <div>
                                        <dd>{format!("{} km", sums.km.round())}</dd>
                                        <dt>"restants"</dt>
                                    </div>
                                    <div>
                                        <dd>{format::grouped_amount(&format::amount(sums.to_collect))}</dd>
                                        <dt>"TND à encaisser"</dt>
                                    </div>
                                </dl>
                            }
                        })
                }}
            </div>
        </header>
        <div class="container tour-body">
            {move || match tour.get() {
                None => view! { <StatusMessage text="Chargement de la tournée…" /> }.into_any(),
                Some(Err(_)) => {
                    view! {
                        <StatusMessage
                            text="Impossible de charger la tournée."
                            retry=move |_| tour.refetch()
                        />
                    }
                        .into_any()
                }
                Some(Ok((todo, done))) => {
                    view! { <Lists todo=todo done=done tab=tab tour=tour /> }.into_any()
                }
            }}
        </div>
    }
}

type Tour = LocalResource<Result<(Vec<Stop>, Vec<Stop>), api::ApiError>>;

#[component]
fn Lists(todo: Vec<Stop>, done: Vec<Stop>, tab: RwSignal<Tab>, tour: Tour) -> impl IntoView {
    let counts = (todo.len(), done.len());
    let tabs = [
        (Tab::Todo, "À faire", counts.0),
        (Tab::Done, "Terminées", counts.1),
    ];
    let now = String::from(js_sys::Date::new_0().to_iso_string());
    let (todo, done) = (StoredValue::new(todo), StoredValue::new(done));

    view! {
        <div class="tour-tabs" role="group" aria-label="Livraisons du jour">
            {tabs
                .map(|(choice, label, count)| {
                    view! {
                        <button
                            type="button"
                            aria-pressed=move || (tab.get() == choice).to_string()
                            on:click=move |_| tab.set(choice)
                        >
                            {format!("{label} ({count})")}
                        </button>
                    }
                })
                .collect_view()}
        </div>
        {move || {
            let (stops, empty) = match tab.get() {
                Tab::Todo => (todo.get_value(), "Plus rien à livrer aujourd'hui."),
                Tab::Done => (done.get_value(), "Aucune livraison terminée aujourd'hui."),
            };
            if stops.is_empty() {
                return view! {
                    <div class="tour-empty">
                        <Icon name="check" />
                        <p>{empty}</p>
                    </div>
                }
                    .into_any();
            }
            let now = now.clone();
            view! {
                <ul class="tour-list">
                    {stops
                        .into_iter()
                        .map(|stop| view! { <StopCard stop=stop now=now.clone() tour=tour /> })
                        .collect_view()}
                </ul>
            }
                .into_any()
        }}
    }
}
