//! `/admin/utilisateurs`: list and filter the accounts.

mod filters;
mod table;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use self::{filters::Filters, table::UserTable};
use super::admin_gate::AdminGate;
use crate::{
    api::{self, Remote},
    components::ui::page_numbers::PageNumbers,
    data::admin::users::{PAGE_SIZE, UserCounts, UserFilter, UserRole},
};

#[component]
pub fn AdminUsersPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Users />
        </AdminGate>
    }
}

#[derive(Clone, Copy)]
struct Choices {
    role: Memo<Option<UserRole>>,
    q: RwSignal<String>,
}

impl Choices {
    fn new() -> Self {
        let query = use_query_map();
        let role = Memo::new(move |_| {
            query.with(|q| q.get("role").and_then(|s| UserRole::from_slug(&s)))
        });
        Self {
            role,
            q: RwSignal::new(String::new()),
        }
    }

    fn filter(self, page: i64) -> UserFilter {
        UserFilter {
            role: self.role.get(),
            q: self.q.get(),
            page,
        }
    }
}

#[component]
fn Users() -> impl IntoView {
    let choices = Choices::new();
    let counts = LocalResource::new(api::admin::users::counts);

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Utilisateurs"</h1>
                    <p class="admin-page-summary">{move || summary(counts)}</p>
                </div>
                <a class="button button-primary" href="/admin/utilisateurs/nouveau">
                    "Créer un compte"
                </a>
            </header>
            <Filters choices=choices counts=counts />
            <UserList choices=choices />
        </div>
    }
}

fn summary(counts: Remote<UserCounts>) -> String {
    counts
        .get()
        .and_then(Result::ok)
        .map(|c| c.summary())
        .unwrap_or_default()
}

#[component]
fn UserList(choices: Choices) -> impl IntoView {
    let page = RwSignal::new((choices.role.get_untracked(), choices.q.get_untracked(), 0i64));

    // Reset to page 0 when role or search changes.
    Effect::new(move |_| {
        let role = choices.role.get();
        let q = choices.q.get();
        page.update(|(r, s, n)| {
            if *r != role || *s != q {
                *r = role;
                *s = q;
                *n = 0;
            }
        });
    });

    let list = LocalResource::new(move || {
        let (_, _, n) = page.get();
        api::admin::users::list(choices.filter(n))
    });

    let go = Callback::new(move |to: i64| {
        page.update(|(_, _, n)| *n = to);
    });

    move || {
        let (_, _, current) = page.get_untracked();
        match list.get() {
            None => view! { <p class="card-note">"Chargement…"</p> }.into_any(),
            Some(Err(_)) => {
                view! { <p class="card-note" role="alert">"Liste indisponible."</p> }.into_any()
            }
            Some(Ok(result)) if result.total == 0 => {
                view! { <p class="card card-note">"Aucun utilisateur ne correspond."</p> }
                    .into_any()
            }
            Some(Ok(result)) => {
                let shown = result.items.len();
                let total = result.total;
                view! {
                    <UserTable items=result.items />
                    <PageNumbers
                        current=current
                        size=PAGE_SIZE
                        shown=shown
                        total=total
                        unit="utilisateurs"
                        on_go=go
                    />
                }
                .into_any()
            }
        }
    }
}
