//! Writing as the connected user.

use gloo_net::http::Response;
use serde::Serialize;

use super::authorized;

#[derive(Debug, PartialEq)]
pub enum SaveError {
    /// The session is over.
    SignedOut,
    /// The backend refused the request with this status.
    Refused(u16),
    /// The backend did not answer as expected.
    Unavailable,
}

impl From<gloo_net::Error> for SaveError {
    fn from(error: gloo_net::Error) -> Self {
        leptos::logging::warn!("save: {error}");
        Self::Unavailable
    }
}

/// The answer, if it is a success.
pub(super) fn accepted(response: Option<Response>) -> Result<Response, SaveError> {
    let response = response.ok_or(SaveError::SignedOut)?;
    match response.status() {
        200..300 => Ok(response),
        status @ 400..500 => Err(SaveError::Refused(status)),
        _ => Err(SaveError::Unavailable),
    }
}

pub(super) async fn delete(path: &str) -> Result<Response, SaveError> {
    accepted(authorized::delete(path).await?)
}

pub(super) async fn post<B: Serialize>(path: &str, body: &B) -> Result<Response, SaveError> {
    accepted(authorized::post(path, body).await?)
}

pub(super) async fn put<B: Serialize>(path: &str, body: &B) -> Result<Response, SaveError> {
    accepted(authorized::put(path, body).await?)
}
