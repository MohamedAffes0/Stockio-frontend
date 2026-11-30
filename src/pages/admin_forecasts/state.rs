//! What the parts of the page share.

use leptos::prelude::*;

use crate::data::forecast::Filter;

#[derive(Clone, Copy)]
pub struct Page {
    pub filter: RwSignal<Filter>,
}

impl Page {
    pub fn new() -> Self {
        Self {
            filter: RwSignal::new(Filter::default()),
        }
    }

    /// Changes the filters, from the first page.
    pub fn show(self, change: impl FnOnce(&mut Filter)) {
        self.filter.update(|filter| {
            filter.page = 0;
            change(filter);
        });
    }
}
