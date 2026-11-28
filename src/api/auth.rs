//! Login and profile of the connected user.

use gloo_net::http::{Request, Response};
use serde::Serialize;

use super::{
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
    let profile = me(&tokens.access_token).await?;
    if !profile.ok() {
        return Err(LoginError::Unavailable);
    }
    let user = profile.json().await?;
    tokens::save(&tokens);
    Ok(user)
}

async fn me(access_token: &str) -> Result<Response, gloo_net::Error> {
    Request::get(&format!("{BASE}/auth/me"))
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

/// The user of the stored session, renewing an expired access token. The tokens
/// are forgotten only when the backend refuses them, not when it is unreachable.
pub async fn current_user() -> Option<User> {
    let mut tokens = tokens::load()?;
    let mut response = me(&tokens.access_token).await.ok()?;
    if response.status() == 401 {
        let renewed = refresh(&tokens.refresh_token).await.ok()?;
        if renewed.status() == 401 {
            tokens::clear();
            return None;
        }
        tokens = renewed.json().await.ok()?;
        tokens::save(&tokens);
        response = me(&tokens.access_token).await.ok()?;
    }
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
