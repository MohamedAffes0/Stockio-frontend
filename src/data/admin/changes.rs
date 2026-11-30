//! Tells the administration menu that what it counts has changed.

use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct AdminChanges(RwSignal<u32>);

impl AdminChanges {
    pub fn new() -> Self {
        Self(RwSignal::new(0))
    }

    pub fn notify(self) {
        self.0.try_update(|count| *count += 1);
    }

    /// Reads again what depends on it after the next change.
    pub fn track(self) {
        self.0.track();
    }
}
