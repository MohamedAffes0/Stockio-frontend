//! What the parts of the page share.

use leptos::prelude::*;

use crate::data::alert_filter::Filter;

#[derive(Clone, Copy)]
pub struct Page {
    pub filter: RwSignal<Filter>,
    /// Alert chosen by the admin; without one, the first of the list is shown.
    pub picked: RwSignal<Option<i64>>,
}

impl Page {
    pub fn new() -> Self {
        Self {
            filter: RwSignal::new(Filter::default()),
            picked: RwSignal::new(None),
        }
    }

    /// Changes the filters, from the first page.
    pub fn show(self, change: impl FnOnce(&mut Filter)) {
        self.filter.update(|filter| {
            filter.page = 0;
            change(filter);
        });
        self.picked.set(None);
    }
}
