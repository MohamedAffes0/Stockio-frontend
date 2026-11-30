//! Calls to the backend.

pub mod account;
pub mod admin_products;
pub mod alerts;
pub mod auth;
pub mod authorized;
pub mod cart;
pub mod catalog;
mod client;
pub mod coupons;
pub mod deliveries;
pub mod forecasts;
pub mod orders;
pub mod product_images;
pub mod product_sheet;
pub mod products;
pub mod profile;
pub mod promotions;
pub mod recommendations;
pub mod register;
pub mod reviews;
pub mod save;
pub mod shipping;
pub mod stats;
pub mod stock;
pub mod targeting;
pub mod tokens;

pub use client::ApiError;

/// Value read from the backend: `None` while loading.
pub type Remote<T> = leptos::prelude::LocalResource<Result<T, ApiError>>;
