//! What the parts of the page share.

use leptos::prelude::*;

/// Clients in the table before asking for more.
const SHOWN: usize = 8;
pub const MORE: usize = 20;

#[derive(Clone, Copy)]
pub struct Page {
    pub shown: RwSignal<usize>,
}

impl Page {
    pub fn new() -> Self {
        Self {
            shown: RwSignal::new(SHOWN),
        }
    }
}
