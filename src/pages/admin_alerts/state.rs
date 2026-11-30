//! What the parts of the page share.

use leptos::prelude::*;

use crate::data::admin::{alert_filter::Filter, changes::AdminChanges};

#[derive(Clone, Copy)]
pub struct Page {
    pub filter: RwSignal<Filter>,
    /// Alert chosen by the admin; without one, the first of the list is shown.
    pub picked: RwSignal<Option<i64>>,
    /// Outcome of the last action.
    pub notice: RwSignal<Option<&'static str>>,
    version: RwSignal<u32>,
    menu: AdminChanges,
}

impl Page {
    pub fn new(menu: AdminChanges) -> Self {
        Self {
            filter: RwSignal::new(Filter::default()),
            picked: RwSignal::new(None),
            notice: RwSignal::new(None),
            version: RwSignal::new(0),
            menu,
        }
    }

    /// Changes the filters, from the first page.
    pub fn show(self, change: impl FnOnce(&mut Filter)) {
        self.filter.update(|filter| {
            filter.page = 0;
            change(filter);
        });
        self.picked.set(None);
        self.notice.set(None);
    }

    /// Shows another page of the same filters.
    pub fn turn(self, to: i64) {
        self.filter.update(|filter| filter.page = to);
        self.picked.set(None);
        self.notice.set(None);
    }

    /// Reads again after the next [`Page::reload`].
    pub fn track(self) {
        self.version.track();
    }

    /// Reads the alerts and the counts again. The page may be gone by then.
    pub fn reload(self) {
        self.version.try_update(|version| *version += 1);
        self.menu.notify();
    }

    pub fn say(self, notice: &'static str) {
        self.notice.try_set(Some(notice));
    }
}
