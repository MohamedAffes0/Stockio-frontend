//! Type tabs with their counts, then severity and status.

use leptos::prelude::*;

use super::state::Page;
use crate::{
    api::{self, ApiError},
    data::admin::alert_filter::{Filter, KINDS, SEVERITIES, STATUSES},
    format::order_number,
};

/// Alerts of each tab, with the severity and status chosen.
async fn counts(filter: Filter) -> Result<Vec<i64>, ApiError> {
    let mut counts = Vec::with_capacity(KINDS.len());
    for (kind, _) in KINDS {
        counts.push(api::admin::alerts::count(Filter { kind, ..filter }).await?);
    }
    Ok(counts)
}

#[component]
pub fn Filters(page: Page) -> impl IntoView {
    // The tab and the page do not change the counts.
    let scope = Memo::new(move |_| {
        let filter = page.filter.get();
        (filter.severity, filter.status)
    });
    let totals = LocalResource::new(move || {
        page.track();
        let (severity, status) = scope.get();
        let filter = Filter {
            severity,
            status,
            ..Filter::default()
        };
        counts(filter)
    });

    view! {
        <div class="alert-filters">
            <div class="alert-tabs" role="group" aria-label="Type d'alerte">
                {KINDS
                    .into_iter()
                    .enumerate()
                    .map(|(index, (kind, name))| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (page.filter.get().kind == kind).to_string()
                                on:click=move |_| page.show(|filter| filter.kind = kind)
                            >
                                {name}
                                <span>
                                    {move || {
                                        let counts = totals.get()?.ok()?;
                                        counts.get(index).copied().map(order_number)
                                    }}
                                </span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="alert-selects">
                <Choice
                    label="Gravité"
                    options=&SEVERITIES
                    value=Signal::derive(move || page.filter.get().severity)
                    on_choice=move |severity| page.show(|filter| filter.severity = severity)
                />
                <Choice
                    label="État"
                    options=&STATUSES
                    value=Signal::derive(move || page.filter.get().status)
                    on_choice=move |status| page.show(|filter| filter.status = status)
                />
            </div>
        </div>
    }
}

#[component]
fn Choice(
    label: &'static str,
    options: &'static [(&'static str, &'static str)],
    value: Signal<&'static str>,
    #[prop(into)] on_choice: Callback<&'static str>,
) -> impl IntoView {
    let choose = move |event| {
        let chosen = event_target_value(&event);
        if let Some((option, _)) = options.iter().find(|(option, _)| *option == chosen) {
            on_choice.run(option);
        }
    };

    view! {
        <select class="pill-select" aria-label=label on:change=choose>
            {options
                .iter()
                .map(|&(option, name)| {
                    view! {
                        <option value=option selected=move || value.get() == option>
                            {name}
                        </option>
                    }
                })
                .collect_view()}
        </select>
    }
}
