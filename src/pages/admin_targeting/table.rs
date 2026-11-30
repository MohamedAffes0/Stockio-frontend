//! The clients, most responsive first.

use leptos::prelude::*;

use super::{
    labels,
    state::{MORE, Page},
};
use crate::{data::targeting::Candidate, format::order_number};

#[component]
pub fn Ranking(page: Page, ranked: Memo<Option<Vec<Candidate>>>) -> impl IntoView {
    let listed = Memo::new(move |_| {
        let limit = page.shown.get();
        ranked.with(|all| {
            let all = all.as_deref().unwrap_or_default();
            all.iter().take(limit).cloned().collect::<Vec<_>>()
        })
    });
    let available = move || ranked.with(|all| all.as_ref().map_or(0, Vec::len));

    view! {
        <table class="targeting-table">
            <thead>
                <tr>
                    <th scope="col">"#"</th>
                    <th scope="col">"Client"</th>
                    <th scope="col">"Dernier achat"</th>
                    <th scope="col" class="targeting-number">"Avec coupon"</th>
                    <th scope="col" class="targeting-number">"Sans coupon"</th>
                    <th scope="col">"Gain (uplift)"</th>
                </tr>
            </thead>
            <tbody>
                {move || {
                    let clients = listed.get();
                    // The bars are drawn against the best gain.
                    let best = clients.first().map_or(0.0, |c| c.uplift_score);
                    clients
                        .into_iter()
                        .enumerate()
                        .map(|(index, client)| row(index + 1, client, best))
                        .collect_view()
                }}
            </tbody>
        </table>
        <footer class="targeting-footer">
            <p>
                {move || {
                    format!(
                        "Affichage de {} clients sur {}",
                        listed.with(Vec::len),
                        order_number(available() as i64),
                    )
                }}
            </p>
            <Show when={move || listed.with(Vec::len) < available()}>
                <button
                    type="button"
                    class="button button-outline"
                    on:click=move |_| page.shown.update(|shown| *shown += MORE)
                >
                    "Afficher plus"
                </button>
            </Show>
        </footer>
    }
}

fn row(rank: usize, client: Candidate, best: f64) -> impl IntoView {
    let width = if best > 0.0 {
        (client.uplift_score * 100.0 / best).clamp(0.0, 100.0)
    } else {
        0.0
    };

    view! {
        <tr>
            <td class="targeting-rank">{rank}</td>
            <td class="targeting-client">
                <strong>{client.full_name}</strong>
                <span>{client.email}</span>
            </td>
            <td class="targeting-last" data-name="Dernier achat">
                {labels::recency(client.recency_days)}
            </td>
            <td class="targeting-number targeting-with" data-name="Avec coupon">
                {labels::probability(client.p_treated)}
            </td>
            <td class="targeting-number targeting-without" data-name="Sans coupon">
                {labels::probability(client.p_control)}
            </td>
            <td class="targeting-gain">
                <span>
                    <span class="gain-bar" aria-hidden="true">
                        <span style:width=format!("{width:.1}%")></span>
                    </span>
                    <strong>{labels::points(client.uplift_score)}</strong>
                </span>
            </td>
        </tr>
    }
}
