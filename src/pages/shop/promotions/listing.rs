//! The discounted products shown, read one page at a time.

use leptos::{prelude::*, task::spawn_local};

use crate::{api, data::models::Product};

/// A multiple of the 2, 3 and 4 columns of the grid.
const PAGE_SIZE: usize = 12;

#[derive(Clone, Copy)]
pub struct Listing {
    pub items: RwSignal<Vec<Product>>,
    /// Every product to show; `None` until the promotions are read.
    ids: RwSignal<Option<Vec<i64>>>,
    /// How many of `ids` have been read.
    read: RwSignal<usize>,
    pub loading: RwSignal<bool>,
    pub failed: RwSignal<bool>,
}

impl Listing {
    pub fn new() -> Self {
        Self {
            items: RwSignal::new(Vec::new()),
            ids: RwSignal::new(None),
            read: RwSignal::new(0),
            loading: RwSignal::new(false),
            failed: RwSignal::new(false),
        }
    }

    /// `None` while loading.
    pub fn total(self) -> Option<u64> {
        let read = self.read.get();
        // Those read but no longer on sale are not counted.
        let missing = read.saturating_sub(self.items.with(Vec::len));
        self.ids
            .with(|ids| ids.as_ref().map(|ids| (ids.len() - missing) as u64))
    }

    /// Reads the products following those shown, unless it is already doing so.
    pub fn load_more(self) {
        if self.loading.get_untracked() {
            return;
        }
        self.loading.set(true);
        self.failed.set(false);
        let known = self.ids.get_untracked();
        let start = self.read.get_untracked();
        spawn_local(async move {
            let result = async {
                let ids = match known {
                    Some(ids) => ids,
                    None => api::shop::promotions::running_ids().await?,
                };
                let end = ids.len().min(start + PAGE_SIZE);
                let page = api::shop::promotions::on_sale(&ids[start..end]).await?;
                Ok::<_, api::ApiError>((ids, end, page))
            }
            .await;
            // The user may have left the page meanwhile.
            match result {
                Ok((ids, end, page)) => {
                    self.items.try_update(|items| items.extend(page));
                    self.read.try_set(end);
                    self.ids.try_set(Some(ids));
                }
                Err(_) => {
                    self.failed.try_set(true);
                }
            }
            self.loading.try_set(false);
        });
    }
}
