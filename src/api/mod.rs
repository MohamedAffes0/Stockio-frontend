//! Calls to the public routes of the backend.

pub mod catalog;
mod client;
mod products;
pub mod promotions;
pub mod recommendations;

pub use client::ApiError;

/// Value read from the backend: `None` while loading.
pub type Remote<T> = leptos::prelude::LocalResource<Result<T, ApiError>>;
