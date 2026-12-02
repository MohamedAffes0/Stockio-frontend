//! What the form and the ranking share.

use std::collections::HashSet;

use leptos::prelude::*;

use crate::data::admin::targeting::Offer;

/// Clients in the table before asking for more.
pub const SHOWN: usize = 8;
pub const MORE: usize = 20;
const DEFAULT_COUNT: usize = 140;

#[derive(Clone, Copy)]
pub struct Page {
    pub offer: RwSignal<Offer>,
    /// Clients wanted, from the top of the ranking.
    pub count: RwSignal<usize>,
    /// Those the admin unchecked.
    pub excluded: RwSignal<HashSet<i64>>,
    pub shown: RwSignal<usize>,
    /// Outcome of the last campaign.
    pub notice: RwSignal<Option<String>>,
    version: RwSignal<u32>,
}

impl Page {
    pub fn new() -> Self {
        Self {
            offer: RwSignal::new(Offer::default()),
            count: RwSignal::new(DEFAULT_COUNT),
            excluded: RwSignal::new(HashSet::new()),
            shown: RwSignal::new(SHOWN),
            notice: RwSignal::new(None),
            version: RwSignal::new(0),
        }
    }

    /// Ranks again after the next [`Page::reload`].
    pub fn track(self) {
        self.version.track();
    }

    /// The clients of a new campaign now have a coupon. The page may be gone.
    pub fn reload(self) {
        self.excluded.try_update(HashSet::clear);
        self.version.try_update(|version| *version += 1);
    }
}
