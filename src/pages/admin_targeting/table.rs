//! The clients of the campaign, most responsive first.

use leptos::prelude::*;

use super::{
    labels,
    state::{MORE, Page},
};
use crate::{data::admin::targeting::Candidate, format::order_number};

#[component]
pub fn Ranking(page: Page, ranked: Memo<Option<Vec<Candidate>>>) -> impl IntoView {
    // Only the clients wanted by the campaign are listed.
    let listed = Memo::new(move |_| {
        let limit = page.count.get().min(page.shown.get());
        ranked.with(|all| {
            let all = all.as_deref().unwrap_or_default();
            all.iter().take(limit).cloned().collect::<Vec<_>>()
        })
    });
    let wanted = move || {
        let available = ranked.with(|all| all.as_ref().map_or(0, Vec::len));
        page.count.get().min(available)
    };
    let selected = move || {
        let count = page.count.get();
        let excluded = page.excluded.get();
        ranked.with(|all| {
            let all = all.as_deref().unwrap_or_default();
            all.iter()
                .take(count)
                .filter(|c| !excluded.contains(&c.client_id))
                .count()
        })
    };

    view! {
        <table class="targeting-table">
            <thead>
                <tr>
                    <th scope="col">
                        <span class="visually-hidden">"Choisi"</span>
                    </th>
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
                        .map(|(index, client)| row(page, index + 1, client, best))
                        .collect_view()
                }}
            </tbody>
        </table>
        <footer class="targeting-footer">
            <p>
                {move || {
                    format!(
                        "Affichage de {} clients, {} sélectionnés",
                        listed.with(Vec::len),
                        order_number(selected() as i64),
                    )
                }}
            </p>
            <Show when={move || listed.with(Vec::len) < wanted()}>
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

fn row(page: Page, rank: usize, client: Candidate, best: f64) -> impl IntoView {
    let id = client.client_id;
    let kept = move || !page.excluded.with(|excluded| excluded.contains(&id));
    let toggle = move |_| {
        page.excluded.update(|excluded| {
            if !excluded.remove(&id) {
                excluded.insert(id);
            }
        });
    };
    let width = if best > 0.0 {
        (client.uplift_score * 100.0 / best).clamp(0.0, 100.0)
    } else {
        0.0
    };

    view! {
        <tr class:excluded=move || !kept()>
            <td class="targeting-check">
                <label>
                    <input type="checkbox" prop:checked=kept on:change=toggle />
                    <span class="visually-hidden">"Offrir un coupon à " {client.full_name.clone()}</span>
                </label>
            </td>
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
