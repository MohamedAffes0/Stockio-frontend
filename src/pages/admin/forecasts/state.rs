//! What the parts of the page share.

use leptos::prelude::*;

use crate::data::admin::{changes::AdminChanges, forecast::Filter};

#[derive(Clone, Copy)]
pub struct Page {
    pub filter: RwSignal<Filter>,
    /// Product of the curve chosen by the admin.
    pub picked: RwSignal<Option<i64>>,
    version: RwSignal<u32>,
    menu: AdminChanges,
}

impl Page {
    pub fn new(menu: AdminChanges, picked: Option<i64>) -> Self {
        Self {
            filter: RwSignal::new(Filter::default()),
            picked: RwSignal::new(picked),
            version: RwSignal::new(0),
            menu,
        }
    }

    /// Changes the filters, from the first page and its first product.
    pub fn show(self, change: impl FnOnce(&mut Filter)) {
        self.filter.update(|filter| {
            filter.page = 0;
            change(filter);
        });
        self.picked.set(None);
    }

    /// Reads again after the next [`Page::reload`].
    pub fn track(self) {
        self.version.track();
    }

    /// Reads the forecasts again, and the counts of the menu: a new forecast
    /// comes with new alerts.
    pub fn reload(self) {
        self.version.try_update(|version| *version += 1);
        self.menu.notify();
    }
}
