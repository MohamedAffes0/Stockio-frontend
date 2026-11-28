//! The tokens of the session, kept in the browser so that a reload keeps it.

use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

const KEY: &str = "stockio.tokens";

#[derive(Clone, Deserialize, Serialize)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
}

pub fn load() -> Option<Tokens> {
    LocalStorage::get(KEY).ok()
}

pub fn save(tokens: &Tokens) {
    // Without storage the session only lasts until the page is reloaded.
    if let Err(error) = LocalStorage::set(KEY, tokens) {
        leptos::logging::warn!("session not stored: {error}");
    }
}

pub fn clear() {
    LocalStorage::delete(KEY);
}
