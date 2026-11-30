//! Creation of a client account.

use gloo_net::http::Request;
use serde::Serialize;

use crate::api::{client::BASE, tokens::Tokens, user::auth};
use crate::data::models::User;

#[derive(Debug, PartialEq)]
pub enum RegisterError {
    /// An account already has this email.
    EmailTaken,
    /// A field was refused by the backend.
    Invalid,
    /// The backend did not answer as expected.
    Unavailable,
}

impl From<gloo_net::Error> for RegisterError {
    fn from(error: gloo_net::Error) -> Self {
        leptos::logging::warn!("register: {error}");
        Self::Unavailable
    }
}

#[derive(Serialize)]
pub struct NewAccount {
    pub full_name: String,
    pub email: String,
    pub password: String,
    pub phone: Option<String>,
}

/// The profile of a new account is empty: only the consent is sent.
#[derive(Serialize)]
struct Consent {
    consent_profiling: bool,
}

/// Creates the account and opens its session. A consent that could not be saved
/// stays refused, which does not undo the account.
pub async fn register(account: &NewAccount, consent: bool) -> Result<User, RegisterError> {
    let response = Request::post(&format!("{BASE}/auth/register"))
        .json(account)?
        .send()
        .await?;
    match response.status() {
        201 => {}
        409 => return Err(RegisterError::EmailTaken),
        422 => return Err(RegisterError::Invalid),
        _ => return Err(RegisterError::Unavailable),
    }
    let tokens: Tokens = response.json().await?;
    if consent {
        save_consent(&tokens.access_token).await;
    }
    auth::open(tokens).await?.ok_or(RegisterError::Unavailable)
}

async fn save_consent(access_token: &str) {
    let request = Request::put(&format!("{BASE}/clients/me"))
        .header("Authorization", &format!("Bearer {access_token}"))
        .json(&Consent {
            consent_profiling: true,
        });
    let result = match request {
        Ok(request) => request.send().await,
        Err(error) => Err(error),
    };
    match result {
        Ok(response) if response.ok() => {}
        Ok(response) => leptos::logging::warn!("consent: HTTP {}", response.status()),
        Err(error) => leptos::logging::warn!("consent: {error}"),
    }
}
