//! `GET` requests returning JSON.

use gloo_net::http::Request;
use serde::de::DeserializeOwned;

/// Address of the backend set when building (`API_BASE=https://api.example.tn`, no trailing
/// slash), needed by the Android app, which has no server to forward the calls.
const API_BASE: Option<&str> = option_env!("API_BASE");

/// Prefix of the calls: the backend itself, or `/api` forwarded to it, see `Trunk.toml`.
pub(super) const BASE: &str = match API_BASE {
    Some(base) => base,
    None => "/api",
};

/// Address of a file stored by the backend (`/uploads/...`); other paths are left as they are.
pub fn asset(path: &str) -> String {
    match API_BASE {
        Some(base) if path.starts_with("/uploads/") => format!("{base}{path}"),
        _ => path.to_string(),
    }
}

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
