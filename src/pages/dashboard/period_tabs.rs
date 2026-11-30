//! Choice of the period, with two dates for a custom one.

use leptos::{ev::SubmitEvent, prelude::*};

use crate::{
    data::{
        admin::period::{Choice, MAX_DAYS, Period},
        day::Day,
    },
    format::month_name,
};

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

#[component]
pub fn PeriodTabs(choice: RwSignal<Choice>, today: Day) -> impl IntoView {
    // A saved custom period shows its tab and its dates.
    let (custom, start) = match choice.get_untracked() {
        Choice::Custom(period) => (true, period),
        _ => (false, Choice::Month.period(today)),
    };
    let custom = RwSignal::new(custom);
    let from = RwSignal::new(start.from.iso());
    let to = RwSignal::new(start.to.iso());
    let refused = RwSignal::new(false);

    let month = capitalized(month_name(today.parts().1));
    let presets = [
        ("7 j".to_owned(), Choice::Week),
        ("30 j".to_owned(), Choice::ThirtyDays),
        (month, Choice::Month),
    ];
    let apply = move |event: SubmitEvent| {
        event.prevent_default();
        let read = |text: RwSignal<String>| Day::parse(&text.get_untracked());
        let period = read(from)
            .zip(read(to))
            .map(|(from, to)| Period { from, to })
            .filter(|period| (1..=MAX_DAYS).contains(&period.days()));
        refused.set(period.is_none());
        if let Some(period) = period {
            choice.set(Choice::Custom(period));
        }
    };

    view! {
        <div class="period">
            <div class="period-tabs" role="group" aria-label="Période">
                {presets
                    .map(|(label, preset)| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || {
                                    (!custom.get() && choice.get() == preset).to_string()
                                }
                                on:click=move |_| {
                                    custom.set(false);
                                    choice.set(preset);
                                }
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
                <button
                    type="button"
                    aria-pressed=move || custom.get().to_string()
                    on:click=move |_| custom.set(true)
                >
                    "Personnalisée"
                </button>
            </div>
            <Show when=move || custom.get()>
                <form class="period-custom" on:submit=apply>
                    <label>
                        "Du "
                        <input type="date" required max=today.iso() bind:value=from />
                    </label>
                    <label>
                        "au "
                        <input type="date" required max=today.iso() bind:value=to />
                    </label>
                    <button type="submit" class="button button-primary">
                        "Afficher"
                    </button>
                    <Show when=move || refused.get()>
                        <p role="alert">"Choisissez des dates en ordre, sur un an au plus."</p>
                    </Show>
                </form>
            </Show>
        </div>
    }
}
