//! The four figures of the period, each compared with the previous one.

use leptos::prelude::*;

use super::{Compared, labels};
use crate::{
    data::{admin::period::Choice, day::Day},
    format::{change, grouped_amount, order_number, short_month, thousandths},
};

/// What the figures are compared with.
fn against(choice: Choice, today: Day) -> String {
    match choice {
        Choice::Week => "vs 7 j précédents".to_owned(),
        Choice::ThirtyDays => "vs 30 j précédents".to_owned(),
        Choice::Month => {
            let previous = choice.previous(today);
            let (_, month, last) = previous.to.parts();
            match last {
                1 => format!("vs {}", labels::short_day(previous.to)),
                _ => format!("vs 1er–{last} {}", short_month(month)),
            }
        }
        Choice::Custom(_) => "vs période précédente".to_owned(),
    }
}

#[component]
pub fn Figures(figures: Compared, today: Day) -> impl IntoView {
    let (current, previous) = (figures.current, figures.previous);
    let against = against(figures.choice, today);
    let millimes = |amount: &Option<String>| amount.as_deref().and_then(thousandths);
    let sales = Some(current.orders.sales.clone());
    let sales_before = Some(previous.orders.sales.clone());

    // Label, value, unit and change.
    let cards = [
        (
            "Chiffre d'affaires",
            grouped_amount(&current.orders.sales),
            "TND",
            change(millimes(&sales), millimes(&sales_before)),
        ),
        (
            "Commandes",
            order_number(current.orders.total),
            "",
            change(Some(current.orders.total), Some(previous.orders.total)),
        ),
        (
            "Panier moyen",
            current
                .orders
                .average_order
                .as_deref()
                .map_or_else(|| "—".to_owned(), grouped_amount),
            "TND",
            change(
                millimes(&current.orders.average_order),
                millimes(&previous.orders.average_order),
            ),
        ),
        (
            "Nouveaux clients",
            order_number(current.new_clients),
            "",
            change(Some(current.new_clients), Some(previous.new_clients)),
        ),
    ];

    view! {
        <ul class="figures">
            {cards
                .map(|(label, value, unit, change)| {
                    let against = against.clone();
                    view! {
                        <li class="card">
                            <span class="figure-label">{label}</span>
                            <p class="figure-value">{value} " " <small>{unit}</small></p>
                            <p class="figure-change">
                                {match change {
                                    Some((up, text)) => {
                                        let arrow = if up { "▲" } else { "▼" };
                                        view! {
                                            <span class:down=!up>{arrow} " " {text}</span>
                                            " "
                                            {against}
                                        }
                                            .into_any()
                                    }
                                    None => view! { "Rien à comparer" }.into_any(),
                                }}
                            </p>
                        </li>
                    }
                })}
        </ul>
    }
}
