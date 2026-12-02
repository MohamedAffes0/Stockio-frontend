//! `/admin/categories/nouveau` and `/admin/categories/:id`: name and icon.

use leptos::{ev::SubmitEvent, prelude::*};
use leptos_router::hooks::{use_navigate, use_params_map};
use web_sys::{File, HtmlInputElement};

use super::gate::AdminGate;
use crate::{
    api,
    components::ui::{form_notice::FormNotice, icon::Icon, text_field::TextField},
    data::{
        admin::categories::icon_problem, categories::Categories, models::Category, saving::Saving,
    },
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        404 => Some("Cette catégorie n'existe plus."),
        409 => Some("Une catégorie porte déjà ce nom."),
        413 => Some("L'icône dépasse 64 Ko."),
        422 => Some("Indiquez un nom et choisissez un SVG sans script."),
        _ => None,
    }
}

#[component]
pub fn AdminCategoryFormPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Form />
        </AdminGate>
    }
}

#[component]
fn Form() -> impl IntoView {
    let params = use_params_map();
    let id = move || params.with(|params| params.get("id").and_then(|id| id.parse::<i32>().ok()));
    // `/nouveau` has no id; an address with a wrong one is an unknown category.
    let editing = move || params.with(|params| params.get("id").is_some());
    let list = LocalResource::new(api::admin::categories::list);

    view! {
        {move || {
            if !editing() {
                return view! { <CategoryForm category=None /> }.into_any();
            }
            match list.get() {
                None => view! { <p class="card-note">"Chargement…"</p> }.into_any(),
                Some(Ok(list)) => {
                    match list.into_iter().find(|category| Some(category.id) == id()) {
                        Some(found) => view! { <CategoryForm category=Some(found) /> }.into_any(),
                        None => {
                            view! { <p class="card-note" role="alert">"Catégorie introuvable."</p> }
                                .into_any()
                        }
                    }
                }
                Some(Err(_)) => {
                    view! { <p class="card-note" role="alert">"Catégorie indisponible."</p> }
                        .into_any()
                }
            }
        }}
    }
}

#[component]
fn CategoryForm(category: Option<Category>) -> impl IntoView {
    let saving = Saving::new();
    let id = category.as_ref().map(|category| category.id);
    let former_icon = category.as_ref().and_then(|category| category.icon.clone());
    let name = RwSignal::new(category.map(|category| category.name).unwrap_or_default());
    // `File` is not `Send`: kept on this thread.
    let icon = RwSignal::new_local(None::<File>);
    let navigate = use_navigate();
    // Read here: a task has no context once it has waited.
    let categories = expect_context::<Categories>().0;
    let title = if id.is_some() {
        "Modifier la catégorie"
    } else {
        "Nouvelle catégorie"
    };

    let choose = move |event: leptos::ev::Event| {
        let input: HtmlInputElement = event_target(&event);
        let file = input.files().and_then(|list| list.get(0));
        match file
            .as_ref()
            .and_then(|file| icon_problem(&file.name(), file.size()))
        {
            Some(problem) => {
                input.set_value("");
                icon.set(None);
                saving.notice.set(Some(Err(problem)));
            }
            None => {
                saving.notice.set(None);
                icon.set(file);
            }
        }
    };
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let name = name.get_untracked().trim().to_owned();
        if name.is_empty() {
            return saving
                .notice
                .set(Some(Err("Indiquez le nom de la catégorie.")));
        }
        let file = icon.get_untracked();
        let navigate = navigate.clone();
        let task = async move {
            api::admin::categories::save(id, &name, file.as_ref()).await?;
            categories.refetch();
            navigate("/admin/categories", Default::default());
            Ok(())
        };
        saving.run(task, "Catégorie enregistrée.", refused);
    };

    view! {
            <div class="admin-page">
                <nav class="admin-crumbs" aria-label="Fil d'Ariane">
                    <ol>
                        <li>
                            <a href="/admin/categories">"Catégories"</a>
                        </li>
                        <li aria-current="page">
                            <Icon name="chevron-right" />
                            {title}
                        </li>
                    </ol>
                </nav>
                <header class="admin-page-head">
                    <h1>{title}</h1>
                </header>
                <form class="card category-form" novalidate on:submit=submit>
                    <TextField id="category-name" label="Nom" kind="text" autocomplete="off" value=name />
                    <div class="field">
                        <label for="category-icon">"Icône (SVG, 64 Ko au plus)"</label>
    <div class="category-form-picker">
                        {former_icon
                            .map(|source| {
                                view! {
                                    <span class="category-form-icon">
                                        <img src=crate::api::asset(&source) alt="Icône actuelle" />
                                    </span>
                                }
                            })}
                        <input
                            id="category-icon"
                            name="category-icon"
                            type="file"
                            accept=".svg,image/svg+xml"
                            on:change=choose
                        />
    </div>
                        {id.map(|_| view! { <p class="field-hint">"Sans nouveau fichier, l'icône actuelle est gardée."</p> })}
                    </div>
                    <FormNotice notice=saving.notice />
                    <div class="category-form-actions">
                        <a class="button button-outline" href="/admin/categories">
                            "Annuler"
                        </a>
                        <button type="submit" class="button button-primary" disabled=saving.sending>
                            "Enregistrer"
                        </button>
                    </div>
                </form>
            </div>
        }
}
