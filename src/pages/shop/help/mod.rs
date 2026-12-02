//! `/aide/contact`: help and contact, for one order with `?commande=`.

mod answers;
mod contact;

use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_query_map};

use self::{answers::answers, contact::Contact};
use crate::{
    api,
    components::{
        order::badge::OrderBadge,
        ui::{
            button_link::{ButtonLink, ButtonStyle},
            icon::Icon,
            status_message::StatusMessage,
        },
    },
    data::{models::Delivery, session::Session, shop::order::PlacedOrder},
    format,
};

type Concerned = Option<(PlacedOrder, Option<Delivery>)>;

/// `None` if it is not an order of the client: the page then stays general.
async fn load(id: Option<i64>) -> Concerned {
    let id = id?;
    let order = api::shop::orders::find(id).await.ok()?;
    let delivery = api::shop::deliveries::of_order(id).await.ok().flatten();
    Some((order, delivery))
}

#[component]
pub fn HelpPage() -> impl IntoView {
    let query = use_query_map();
    let session = expect_context::<Session>();
    let id = Memo::new(move |_| query.read().get("commande").and_then(|id| id.parse().ok()));
    let is_client =
        Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "client"));
    // Visitors can read the page: they just have no order to show.
    let found = LocalResource::new(move || {
        let wanted = id.get().filter(|_| is_client.get());
        load(wanted)
    });

    view! {
        {move || match found.get() {
            None => view! { <StatusMessage text="Chargement…" /> }.into_any(),
            Some(concerned) => view! { <Help concerned=concerned /> }.into_any(),
        }}
    }
}

#[component]
fn Help(concerned: Concerned) -> impl IntoView {
    let (order, delivery) = match concerned {
        Some((order, delivery)) => (Some(order), delivery),
        None => (None, None),
    };
    let id = order.as_ref().map(|order| order.id);
    let status = order.as_ref().map(|order| order.status.clone());
    let number = id.map(format::order_number);
    let now = String::from(js_sys::Date::new_0().to_iso_string());
    let list = answers(status.as_deref(), delivery.as_ref(), &now);
    // The carrier is only worth calling while the parcel travels.
    let carrier = delivery.filter(|_| status.as_deref() == Some("shipped"));
    let back = id.map_or_else(|| "/".to_owned(), |id| format!("/commandes/{id}"));
    let title = match id {
        Some(_) => "Un problème avec cette commande\u{a0}?",
        None => "Besoin d'aide\u{a0}?",
    };

    view! {
        <div class="container help">
            <header class="help-heading">
                <A href=back.clone() attr:class="help-back" attr:aria-label="Retour">
                    <Icon name="chevron-left" />
                </A>
                <h1>{title}</h1>
            </header>
            {order
                .map(|order| {
                    let summary = format!(
                        "Passée le {} · {}",
                        format::short_date(&order.ordered_at),
                        format::price(&order.total),
                    );
                    view! {
                        <div class="help-order">
                            <p>
                                <strong>"Commande n° " {number.clone()}</strong>
                                <span>{summary}</span>
                            </p>
                            <OrderBadge status=order.status />
                        </div>
                    }
                })}
            <div class="help-columns">
                <section class="help-answers" aria-labelledby="help-answers-title">
                    <h2 id="help-answers-title">"Questions fréquentes"</h2>
                    {list
                        .into_iter()
                        .map(|(question, answer)| {
                            view! {
                                <details>
                                    <summary>
                                        {question}
                                        <Icon name="chevron-right" />
                                    </summary>
                                    <p>{answer}</p>
                                </details>
                            }
                        })
                        .collect_view()}
                    <ButtonLink
                        href=if id.is_some() { back } else { "/commandes".to_owned() }
                        style=ButtonStyle::Outline
                    >
                        {if id.is_some() { "Ouvrir la commande" } else { "Mes commandes" }}
                        <Icon name="arrow-right" />
                    </ButtonLink>
                </section>
                <Contact number=number carrier=carrier />
            </div>
        </div>
    }
}
