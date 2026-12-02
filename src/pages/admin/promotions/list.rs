//! The promotions of the chosen tab, page by page.

use leptos::prelude::*;

use super::{Page, table::PromotionTable};
use crate::{
    api,
    components::ui::page_numbers::PageNumbers,
    data::admin::promotions::{PAGE_SIZE, Tab},
};

#[component]
pub fn List(page: Page) -> impl IntoView {
    // The page, and the tab it was chosen in: another tab starts over.
    let number = RwSignal::new((Tab::default(), 0));
    let shown = Memo::new(move |_| {
        let tab = page.tab.get();
        let (of, number) = number.get();
        (tab, if of == tab { number } else { 0 })
    });
    let rows = LocalResource::new(move || {
        page.track();
        let (tab, number) = shown.get();
        api::admin::promotions::page(tab, number)
    });
    let go = Callback::new(move |to| number.set((page.tab.get_untracked(), to)));

    move || {
        let (tab, current) = shown.get_untracked();
        let list = match rows.get() {
            None => return view! { <p class="card-note">"Chargement…"</p> }.into_any(),
            Some(Err(_)) => {
                return view! { <p class="card-note" role="alert">"Liste indisponible."</p> }
                    .into_any();
            }
            Some(Ok(list)) => list,
        };
        if list.total == 0 {
            return view! { <p class="card card-note">{tab.empty()}</p> }.into_any();
        }
        let (count, total) = (list.items.len(), list.total);
        view! {
            <PromotionTable page=page tab=tab items=list.items />
            <PageNumbers
                current=current
                size=PAGE_SIZE
                shown=count
                total=total
                unit="promotions"
                on_go=go
            />
        }
        .into_any()
    }
}
