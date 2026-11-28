//! Addresses of the catalogue.

use leptos_router::location::Url;

/// The catalogue limited to one category, found by its name.
pub fn category(name: &str) -> String {
    format!("/catalogue?categorie={}", Url::escape(name))
}

/// The catalogue limited to the products matching a text.
pub fn search(text: &str) -> String {
    format!("/catalogue?q={}", Url::escape(text))
}
