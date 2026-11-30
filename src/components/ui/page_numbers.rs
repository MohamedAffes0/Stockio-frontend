//! Place of a page in a list, and a button for each page nearby.

use leptos::prelude::*;

use crate::format::order_number;

/// Pages offered from page `current` of `count` (from 0): the first, the last
/// and the ones around the current one; `None` stands for those left out.
fn offered(current: i64, count: i64) -> Vec<Option<i64>> {
    // Three in a row, kept inside the list.
    let start = (current - 1).min(count - 3).max(0);
    let mut pages: Vec<i64> = (start..count.min(start + 3)).collect();
    pages.extend([0, count - 1]);
    pages.sort_unstable();
    pages.dedup();

    let mut offered = Vec::new();
    let mut previous = -1;
    for page in pages.into_iter().filter(|page| *page >= 0) {
        match page - previous {
            1 => {}
            // A single page left out is shorter written than elided.
            2 => offered.push(Some(page - 1)),
            _ => offered.push(None),
        }
        offered.push(Some(page));
        previous = page;
    }
    offered
}

#[component]
pub fn PageNumbers(
    /// From 0.
    current: i64,
    size: i64,
    shown: usize,
    total: i64,
    /// What is listed, in the plural.
    unit: &'static str,
    #[prop(into)] on_go: Callback<i64>,
) -> impl IntoView {
    let count = (total + size - 1) / size;
    let start = current * size;
    let listed = if total > 1 {
        unit
    } else {
        unit.trim_end_matches('s')
    };
    let place = if shown == 0 {
        format!("Page vide sur {} {listed}", order_number(total))
    } else {
        format!(
            "{} – {} sur {} {listed}",
            order_number(start + 1),
            order_number(start + shown as i64),
            order_number(total)
        )
    };

    view! {
        <nav class="pager page-numbers" aria-label=format!("Pages de {unit}")>
            <p>{place}</p>
            {(count > 1)
                .then(|| {
                    view! {
                        <ul>
                            {offered(current, count)
                                .into_iter()
                                .map(|page| match page {
                                    Some(page) => {
                                        view! {
                                            <li>
                                                <button
                                                    type="button"
                                                    aria-label=format!("Page {}", page + 1)
                                                    aria-current=(page == current).then_some("page")
                                                    on:click=move |_| on_go.run(page)
                                                >
                                                    {page + 1}
                                                </button>
                                            </li>
                                        }
                                            .into_any()
                                    }
                                    None => view! { <li aria-hidden="true">"…"</li> }.into_any(),
                                })
                                .collect_view()}
                        </ul>
                    }
                })}
        </nav>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_the_ends_and_the_pages_around() {
        let pages = |current, count| {
            offered(current, count)
                .into_iter()
                .map(|page| page.map_or("…".to_owned(), |page| (page + 1).to_string()))
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(pages(0, 84), "1 2 3 … 84");
        assert_eq!(pages(41, 84), "1 … 41 42 43 … 84");
        assert_eq!(pages(83, 84), "1 … 82 83 84");
        assert_eq!(pages(3, 84), "1 2 3 4 5 … 84");
        assert_eq!(pages(0, 2), "1 2");
        assert_eq!(pages(0, 1), "1");
    }
}
