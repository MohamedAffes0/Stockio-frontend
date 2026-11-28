//! Changes the connected user makes to their account.

use gloo_net::http::Response;
use serde::Serialize;

use super::{ApiError, authorized};
use crate::data::{models::User, profile::ClientProfile};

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

async fn put<B: Serialize>(path: &str, body: &B) -> Result<Response, SaveError> {
    let response = authorized::put(path, body)
        .await?
        .ok_or(SaveError::SignedOut)?;
    match response.status() {
        200..300 => Ok(response),
        status @ 400..500 => Err(SaveError::Refused(status)),
        _ => Err(SaveError::Unavailable),
    }
}

/// The whole account is replaced: a missing phone removes it.
#[derive(Serialize)]
pub struct Identity {
    pub full_name: String,
    pub email: String,
    pub phone: Option<String>,
}

pub async fn save_identity(user_id: i64, identity: &Identity) -> Result<User, SaveError> {
    let response = put(&format!("/users/{user_id}"), identity).await?;
    Ok(response.json().await?)
}

#[derive(Serialize)]
pub struct PasswordChange {
    pub current_password: String,
    pub new_password: String,
}

pub async fn change_password(user_id: i64, change: &PasswordChange) -> Result<(), SaveError> {
    put(&format!("/users/{user_id}/password"), change).await?;
    Ok(())
}

/// The optional profile of a client.
pub async fn client_profile() -> Result<ClientProfile, ApiError> {
    authorized::get("/clients/me").await
}

/// The whole profile is replaced: send every field.
pub async fn save_client_profile(profile: &ClientProfile) -> Result<(), SaveError> {
    put("/clients/me", profile).await?;
    Ok(())
}
