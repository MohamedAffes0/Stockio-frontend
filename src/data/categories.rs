//! The categories, loaded once for every part of the page.

use leptos::prelude::*;

use super::models::Category;
use crate::api::{self, Remote};

/// Provided by `App`.
#[derive(Clone, Copy)]
pub struct Categories(pub Remote<Vec<Category>>);

impl Categories {
    pub fn load() -> Self {
        Self(LocalResource::new(api::shop::catalog::categories))
    }

    /// Empty until they are loaded, for the menus that can do without them.
    pub fn names() -> Vec<String> {
        expect_context::<Self>()
            .0
            .get()
            .and_then(Result::ok)
            .unwrap_or_default()
            .into_iter()
            .map(|category| category.name)
            .collect()
    }
}
