//! Requests of the connected user, renewing an expired access token.

use gloo_net::http::{Request, RequestBuilder, Response};
use serde::{Serialize, de::DeserializeOwned};

use super::{
    ApiError,
    client::BASE,
    tokens::{self, Tokens},
};

fn with_token(request: RequestBuilder, access_token: &str) -> RequestBuilder {
    request.header("Authorization", &format!("Bearer {access_token}"))
}

pub(super) async fn get_with(access_token: &str, path: &str) -> Result<Response, gloo_net::Error> {
    with_token(Request::get(&format!("{BASE}{path}")), access_token)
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

/// Sends a request, and again with a new access token if the old one expired.
/// `None` without a session; the tokens are forgotten only when the backend
/// refuses them, not when it is unreachable.
async fn send(
    request: impl Fn(&str) -> Result<Request, gloo_net::Error>,
) -> Result<Option<Response>, gloo_net::Error> {
    let Some(mut tokens) = tokens::load() else {
        return Ok(None);
    };
    let response = request(&tokens.access_token)?.send().await?;
    if response.status() != 401 {
        return Ok(Some(response));
    }
    let renewed = refresh(&tokens.refresh_token).await?;
    if renewed.status() == 401 {
        tokens::clear();
        return Ok(None);
    }
    tokens = renewed.json::<Tokens>().await?;
    tokens::save(&tokens);
    Ok(Some(request(&tokens.access_token)?.send().await?))
}

/// The raw answer to a `GET`.
pub(super) async fn fetch(path: &str) -> Result<Option<Response>, gloo_net::Error> {
    send(|token| with_token(Request::get(&format!("{BASE}{path}")), token).build()).await
}

/// The raw answer to a `DELETE`.
pub(super) async fn delete(path: &str) -> Result<Option<Response>, gloo_net::Error> {
    send(|token| with_token(Request::delete(&format!("{BASE}{path}")), token).build()).await
}

/// The raw answer to a `POST` of a JSON body.
pub(super) async fn post<B: Serialize>(
    path: &str,
    body: &B,
) -> Result<Option<Response>, gloo_net::Error> {
    send(|token| with_token(Request::post(&format!("{BASE}{path}")), token).json(body)).await
}

/// The raw answer to a `POST` of a form with files. The browser writes the
/// `Content-Type` with its boundary.
pub(super) async fn post_form(
    path: &str,
    form: &web_sys::FormData,
) -> Result<Option<Response>, gloo_net::Error> {
    send(|token| with_token(Request::post(&format!("{BASE}{path}")), token).body(form.clone()))
        .await
}

/// The raw answer to a `PUT` of a form, written as `post_form`.
pub(super) async fn put_form(
    path: &str,
    form: &web_sys::FormData,
) -> Result<Option<Response>, gloo_net::Error> {
    send(|token| with_token(Request::put(&format!("{BASE}{path}")), token).body(form.clone())).await
}

/// The raw answer to a `PUT` of a JSON body.
pub(super) async fn put<B: Serialize>(
    path: &str,
    body: &B,
) -> Result<Option<Response>, gloo_net::Error> {
    send(|token| with_token(Request::put(&format!("{BASE}{path}")), token).json(body)).await
}

/// Reads JSON as the connected user, `None` on `404`.
pub async fn get_optional<T: DeserializeOwned>(path: &str) -> Result<Option<T>, ApiError> {
    match fetch(path).await? {
        Some(response) if response.status() == 404 => Ok(None),
        Some(response) if response.ok() => Ok(Some(response.json().await?)),
        Some(response) => Err(ApiError(format!("HTTP {}", response.status()))),
        None => Err(ApiError("no session".to_owned())),
    }
}

/// Reads JSON as the connected user.
pub async fn get<T: DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    let result = match fetch(path).await? {
        Some(response) if response.ok() => response.json().await.map_err(ApiError::from),
        Some(response) => Err(ApiError(format!("HTTP {}", response.status()))),
        None => Err(ApiError("no session".to_owned())),
    };
    result.inspect_err(|ApiError(reason)| leptos::logging::warn!("GET {path}: {reason}"))
}
