//! Addresses of the catalogue.

use leptos_router::location::Url;

/// The catalogue limited to one category, found by its name.
pub fn category(name: &str) -> String {
    format!("/catalogue?categorie={}", Url::escape(name))
}
