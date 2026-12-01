//! The steps of the order, done and to come.

use leptos::prelude::*;

use crate::data::admin::{
    order_detail::OrderSheet,
    order_history::{self, Progress},
};

#[component]
pub fn History(order: OrderSheet, now: String) -> impl IntoView {
    view! {
        <section class="admin-order-card" aria-labelledby="order-history-title">
            <h2 id="order-history-title">"Historique"</h2>
            <ol class="admin-order-steps">
                {order_history::steps(&order, &now)
                    .into_iter()
                    .map(|step| {
                        let class = match step.progress {
                            Progress::Done => "done",
                            Progress::Current => "current",
                            Progress::Next => "next",
                        };
                        view! {
                            <li
                                class=class
                                aria-current=(step.progress == Progress::Current).then_some("step")
                            >
                                <strong>{step.name}</strong>
                                <span>{step.detail}</span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </section>
    }
}
