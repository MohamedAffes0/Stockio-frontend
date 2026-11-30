//! Login and profile of the connected user.

use gloo_net::http::Request;
use serde::Serialize;

use crate::api::{
    authorized,
    client::BASE,
    tokens::{self, Tokens},
};
use crate::data::models::User;

#[derive(Debug, PartialEq)]
pub enum LoginError {
    /// Wrong email or password.
    Refused,
    /// Too many failures: seconds to wait.
    TooManyAttempts(u64),
    /// The backend did not answer as expected.
    Unavailable,
}

impl From<gloo_net::Error> for LoginError {
    fn from(error: gloo_net::Error) -> Self {
        leptos::logging::warn!("login: {error}");
        Self::Unavailable
    }
}

#[derive(Serialize)]
struct Credentials<'a> {
    email: &'a str,
    password: &'a str,
}

/// Opens a session: the tokens are kept, the profile is returned.
pub async fn login(email: &str, password: &str) -> Result<User, LoginError> {
    let response = Request::post(&format!("{BASE}/auth/login"))
        .json(&Credentials { email, password })?
        .send()
        .await?;
    match response.status() {
        200 => {}
        401 => return Err(LoginError::Refused),
        429 => {
            let wait = response.headers().get("retry-after");
            let seconds = wait.and_then(|value| value.parse().ok()).unwrap_or(60);
            return Err(LoginError::TooManyAttempts(seconds));
        }
        _ => return Err(LoginError::Unavailable),
    }
    let tokens: Tokens = response.json().await?;
    open(tokens).await?.ok_or(LoginError::Unavailable)
}

/// Reads the profile of new tokens and keeps them. `None` if it is refused.
pub(super) async fn open(tokens: Tokens) -> Result<Option<User>, gloo_net::Error> {
    let profile = authorized::get_with(&tokens.access_token, "/auth/me").await?;
    if !profile.ok() {
        return Ok(None);
    }
    let user = profile.json().await?;
    tokens::save(&tokens);
    Ok(Some(user))
}

/// The user of the stored session.
pub async fn current_user() -> Option<User> {
    let response = authorized::fetch("/auth/me").await.ok()??;
    match response.status() {
        200 => response.json().await.ok(),
        // The account no longer exists.
        401 | 404 => {
            tokens::clear();
            None
        }
        _ => None,
    }
}
