//! Changes the connected user makes to their account.

use serde::Serialize;

use crate::api::{
    ApiError, authorized,
    save::{SaveError, put},
};
use crate::data::{carrier::CarrierProfile, models::User, shop::profile::ClientProfile};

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

/// The company, vehicle and zone of a carrier.
pub async fn carrier_profile(user_id: i64) -> Result<CarrierProfile, ApiError> {
    authorized::get(&format!("/carriers/{user_id}")).await
}

pub async fn save_carrier_profile(user_id: i64, profile: &CarrierProfile) -> Result<(), SaveError> {
    put(&format!("/carriers/{user_id}"), profile).await?;
    Ok(())
}
