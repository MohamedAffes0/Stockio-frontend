//! `/admin/categories`: the categories and how many products each holds.

mod card;
mod menu;

use leptos::prelude::*;

use self::card::CategoryCard;
use super::admin_gate::AdminGate;
use crate::{
    api::{self, Remote},
    components::ui::form_notice::FormNotice,
    data::{admin::categories::summary, categories::Categories, models::Category, saving::Saving},
};

#[component]
pub fn AdminCategoriesPage() -> impl IntoView {
    view! {
        <AdminGate>
            <CategoryList />
        </AdminGate>
    }
}

/// Reads again the list of the page, and the one the menus of the site use.
#[derive(Clone, Copy)]
struct Reload {
    page: Remote<Vec<Category>>,
    site: Remote<Vec<Category>>,
}

impl Reload {
    fn run(self) {
        self.page.refetch();
        self.site.refetch();
    }
}

#[component]
fn CategoryList() -> impl IntoView {
    let list = LocalResource::new(api::admin::categories::list);
    let saving = Saving::new();
    // The site's list is read here: a task has no context once it has waited.
    let reload = Reload {
        page: list,
        site: expect_context::<Categories>().0,
    };

    view! {
        <div class="admin-page">
            <header class="admin-page-head">
                <div>
                    <h1>"Catégories"</h1>
                    <p class="admin-page-summary">
                        {move || {
                            list.get().and_then(Result::ok).map(|list| summary(&list)).unwrap_or_default()
                        }}
                    </p>
                </div>
                <a class="button button-primary" href="/admin/categories/nouveau">
                    "Nouvelle catégorie"
                </a>
            </header>
            <FormNotice notice=saving.notice />
            {move || match list.get() {
                None => view! { <p class="card-note">"Chargement des catégories…"</p> }.into_any(),
                Some(Err(_)) => {
                    view! { <p class="card-note" role="alert">"Catégories indisponibles."</p> }
                        .into_any()
                }
                Some(Ok(list)) if list.is_empty() => {
                    view! { <p class="card card-note">"Aucune catégorie."</p> }.into_any()
                }
                Some(Ok(list)) => {
                    view! {
                        <ul class="category-cards">
                            {list
                                .into_iter()
                                .map(|category| {
                                    view! {
                                        <CategoryCard category=category saving=saving reload=reload />
                                    }
                                })
                                .collect_view()}
                        </ul>
                        <p class="card-note">
                            "Une catégorie qui contient des produits ne peut pas être supprimée."
                        </p>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
