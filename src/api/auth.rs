//! Login and profile of the connected user.

use gloo_net::http::{Request, Response};
use serde::{Serialize, de::DeserializeOwned};

use super::{
    ApiError,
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
    let profile = get_with(&tokens.access_token, "/auth/me").await?;
    if !profile.ok() {
        return Ok(None);
    }
    let user = profile.json().await?;
    tokens::save(&tokens);
    Ok(Some(user))
}

async fn get_with(access_token: &str, path: &str) -> Result<Response, gloo_net::Error> {
    Request::get(&format!("{BASE}{path}"))
        .header("Authorization", &format!("Bearer {access_token}"))
        .send()
        .await
}

#[derive(Serialize)]
struct Refresh<'a> {
    refresh_token: &'a str,
}

async fn refresh(refresh_token: &str) -> Result<Response, gloo_net::Error> {
    Request::post(&format!("{BASE}/auth/refresh"))
        .json(&Refresh { refresh_token })?
        .send()
        .await
}

/// A `GET` of the connected user, renewing an expired access token. `None`
/// without a session; the tokens are forgotten only when the backend refuses
/// them, not when it is unreachable.
async fn authorized(path: &str) -> Result<Option<Response>, gloo_net::Error> {
    let Some(mut tokens) = tokens::load() else {
        return Ok(None);
    };
    let response = get_with(&tokens.access_token, path).await?;
    if response.status() != 401 {
        return Ok(Some(response));
    }
    let renewed = refresh(&tokens.refresh_token).await?;
    if renewed.status() == 401 {
        tokens::clear();
        return Ok(None);
    }
    tokens = renewed.json().await?;
    tokens::save(&tokens);
    Ok(Some(get_with(&tokens.access_token, path).await?))
}

/// Reads JSON as the connected user.
pub async fn get<T: DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    let result = match authorized(path).await? {
        Some(response) if response.ok() => response.json().await.map_err(ApiError::from),
        Some(response) => Err(ApiError(format!("HTTP {}", response.status()))),
        None => Err(ApiError("no session".to_owned())),
    };
    result.inspect_err(|ApiError(reason)| leptos::logging::warn!("GET {path}: {reason}"))
}

/// The user of the stored session.
pub async fn current_user() -> Option<User> {
    let response = authorized("/auth/me").await.ok()??;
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
