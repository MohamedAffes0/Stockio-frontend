//! Calls to the backend.

pub mod admin;
pub mod authorized;
mod client;
pub mod save;
pub mod shop;
pub mod tokens;
pub mod user;

pub use client::{asset, ApiError};

/// Value read from the backend: `None` while loading.
pub type Remote<T> = leptos::prelude::LocalResource<Result<T, ApiError>>;
