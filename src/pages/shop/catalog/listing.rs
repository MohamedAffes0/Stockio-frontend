//! The products shown, read one page at a time.

use leptos::{prelude::*, task::spawn_local};

use crate::{api, data::models::Product};

/// A multiple of the 2 and 3 columns of the grid.
const PAGE_SIZE: usize = 12;

#[derive(Clone, Copy)]
pub struct Listing {
    pub items: RwSignal<Vec<Product>>,
    /// `None` until the first page is read.
    pub total: RwSignal<Option<u64>>,
    pub loading: RwSignal<bool>,
    pub failed: RwSignal<bool>,
}

impl Listing {
    pub fn new() -> Self {
        Self {
            items: RwSignal::new(Vec::new()),
            total: RwSignal::new(None),
            loading: RwSignal::new(false),
            failed: RwSignal::new(false),
        }
    }

    /// Reads the products following those shown, unless it is already doing so.
    pub fn load_more(self, category_id: Option<i32>, search: Option<String>) {
        if self.loading.get_untracked() {
            return;
        }
        self.loading.set(true);
        self.failed.set(false);
        let offset = self.items.with_untracked(Vec::len);
        spawn_local(async move {
            let page =
                api::shop::products::page(category_id, search.as_deref(), offset, PAGE_SIZE).await;
            // The user may have chosen another filter meanwhile.
            match page {
                Ok(page) => {
                    self.items.try_update(|items| items.extend(page.items));
                    self.total.try_set(Some(page.total));
                }
                Err(_) => {
                    self.failed.try_set(true);
                }
            }
            self.loading.try_set(false);
        });
    }
}
