//! The chips choosing which orders are listed.

use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Filter {
    All,
    Ongoing,
    Delivered,
    Cancelled,
}

impl Filter {
    pub fn keeps(self, status: &str) -> bool {
        match self {
            Self::All => true,
            Self::Ongoing => matches!(status, "pending" | "confirmed" | "shipped"),
            Self::Delivered => status == "delivered",
            Self::Cancelled => status == "cancelled",
        }
    }
}

#[component]
pub fn Chips(
    selected: RwSignal<Filter>,
    /// Number of orders still on their way.
    ongoing: usize,
    #[prop(into)] on_change: Callback<()>,
) -> impl IntoView {
    let ongoing = match ongoing {
        0 => "En cours".to_owned(),
        count => format!("En cours ({count})"),
    };
    let chips = [
        (Filter::All, "Toutes".to_owned()),
        (Filter::Ongoing, ongoing),
        (Filter::Delivered, "Livrées".to_owned()),
        (Filter::Cancelled, "Annulées".to_owned()),
    ];

    view! {
        <div class="orders-filters">
            <div class="container" role="group" aria-label="Filtrer les commandes">
                {chips
                    .map(|(filter, label)| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (selected.get() == filter).to_string()
                                on:click=move |_| {
                                    selected.set(filter);
                                    on_change.run(());
                                }
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
