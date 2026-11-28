//! `GET` requests returning JSON.

use gloo_net::http::Request;
use serde::de::DeserializeOwned;

/// Prefix forwarded to the backend, see `Trunk.toml`.
pub(super) const BASE: &str = "/api";

/// Why a call failed, for the console: the page only says that it did.
#[derive(Clone, Debug)]
pub struct ApiError(pub String);

impl From<gloo_net::Error> for ApiError {
    fn from(error: gloo_net::Error) -> Self {
        Self(error.to_string())
    }
}

pub async fn get<T: DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    fetch(path).await.inspect_err(|ApiError(reason)| {
        leptos::logging::warn!("GET {path}: {reason}");
    })
}

async fn fetch<T: DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    let response = Request::get(&format!("{BASE}{path}")).send().await?;
    if !response.ok() {
        return Err(ApiError(format!("HTTP {}", response.status())));
    }
    Ok(response.json().await?)
}

/// Like `get`, with `None` for what does not exist.
pub async fn get_optional<T: DeserializeOwned>(path: &str) -> Result<Option<T>, ApiError> {
    let response = Request::get(&format!("{BASE}{path}")).send().await?;
    match response.status() {
        404 => Ok(None),
        200 => Ok(Some(response.json().await?)),
        status => {
            leptos::logging::warn!("GET {path}: HTTP {status}");
            Err(ApiError(format!("HTTP {status}")))
        }
    }
}
