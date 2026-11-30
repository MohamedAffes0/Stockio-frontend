//! Orders of the period by status, the most frequent first.

use leptos::prelude::*;

use super::{Compared, labels};
use crate::{
    api::Remote,
    data::{
        admin::{dashboard::OrderFigures, period::Choice},
        day::Day,
    },
    format::{month_name, order_number, share},
};

fn during(choice: Choice, today: Day) -> String {
    match choice {
        Choice::Month => format!("en {}", month_name(today.parts().1)),
        _ => format!("· {}", labels::range(choice.period(today))),
    }
}

fn rows(figures: &OrderFigures) -> [(&'static str, i64); 6] {
    let mut rows = [
        ("Livrées", figures.delivered),
        ("Annulées", figures.cancelled),
        ("Retournées", figures.returned),
        ("Confirmées", figures.confirmed),
        ("Expédiées", figures.shipped),
        ("En attente", figures.pending),
    ];
    rows.sort_by_key(|(_, count)| -count);
    rows
}

#[component]
pub fn Statuses(overview: Remote<Compared>, today: Day) -> impl IntoView {
    view! {
        <section class="card statuses">
            <h2>"Commandes par statut"</h2>
            {move || {
                let compared = match overview.get() {
                    Some(Ok(compared)) => compared,
                    Some(Err(_)) => {
                        let note = view! {
                            <p class="card-note" role="alert">"Statuts indisponibles."</p>
                        };
                        return note.into_any();
                    }
                    None => return view! { <p class="card-note">"Chargement…"</p> }.into_any(),
                };
                let figures = compared.current.orders;
                let total = figures.total;
                view! {
                        <p class="card-subtitle">
                            {order_number(total)} " commandes " {during(compared.choice, today)}
                        </p>
                        <ul>
                            {rows(&figures)
                                .map(|(name, count)| {
                                    let part = count as f64 * 100.0 / total.max(1) as f64;
                                    view! {
                                        <li>
                                            <span>{name}</span>
                                            <small>
                                                {order_number(count)} " · " {share(count, total)}
                                            </small>
                                            <span class="statuses-track" aria-hidden="true">
                                                <span style:width=format!("{part:.2}%")></span>
                                            </span>
                                        </li>
                                    }
                                })}
                        </ul>
                }
                    .into_any()
            }}
        </section>
    }
}
