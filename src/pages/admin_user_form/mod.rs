//! `/admin/utilisateurs/nouveau` and `/admin/utilisateurs/:id`: add or edit.

mod fields;
mod form;

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use self::form::UserForm;
use super::admin_gate::AdminGate;
use crate::{api, data::admin::users::UserDetail};

#[component]
pub fn AdminUserFormPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Form />
        </AdminGate>
    }
}

#[derive(Clone)]
struct Start {
    pub(crate) id: Option<i64>,
    pub(crate) full_name: String,
    pub(crate) email: String,
    pub(crate) phone: String,
    pub(crate) role: String,
    pub(crate) is_active: bool,
}

impl Start {
    fn blank() -> Self {
        Self {
            id: None,
            full_name: String::new(),
            email: String::new(),
            phone: String::new(),
            role: "client".to_owned(),
            is_active: true,
        }
    }

    fn of(user: UserDetail) -> Self {
        Self {
            id: Some(user.id),
            full_name: user.full_name,
            email: user.email,
            phone: user.phone.unwrap_or_default(),
            role: user.role,
            is_active: user.is_active,
        }
    }
}

async fn load(id: Option<i64>) -> Result<Option<Start>, ()> {
    let Some(id) = id else {
        return Ok(Some(Start::blank()));
    };
    let found = api::admin::users::find(id).await.map_err(|_| ())?;
    Ok(found.map(Start::of))
}

#[component]
fn Form() -> impl IntoView {
    let params = use_params_map();
    let id = move || params.with(|p| p.get("id").and_then(|s| s.parse::<i64>().ok()));
    let started = LocalResource::new(move || load(id()));

    move || match started.get() {
        None => view! { <p class="card-note">"Chargement…"</p> }.into_any(),
        Some(Ok(Some(start))) => view! { <UserForm start=start /> }.into_any(),
        Some(Ok(None)) => {
            view! { <p class="card-note" role="alert">"Utilisateur introuvable."</p> }.into_any()
        }
        Some(Err(())) => {
            view! { <p class="card-note" role="alert">"Données indisponibles."</p> }.into_any()
        }
    }
}
