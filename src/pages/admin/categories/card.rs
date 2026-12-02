//! One category: its icon, its name and how many products it holds.

use leptos::prelude::*;

use super::Reload;
use crate::{
    api,
    components::ui::{icon::Icon, row_menu::RowMenu},
    data::{admin::categories::in_use, models::Category, saving::Saving},
    format,
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        404 => Some("Cette catégorie n'existe plus."),
        409 => Some("Cette catégorie est encore utilisée par des produits ou des clients."),
        _ => None,
    }
}

#[component]
pub fn CategoryCard(category: Category, saving: Saving, reload: Reload) -> impl IntoView {
    let Category { id, name, icon, .. } = category.clone();
    let count = category.product_count.unwrap_or(0);
    let label = format!("Actions de {name}");
    let locked = in_use(&category).then_some("Elle contient des produits.");
    let remove = move || {
        let task = async move {
            api::admin::categories::delete(id).await?;
            reload.run();
            Ok(())
        };
        saving.run(task, "Catégorie supprimée.", refused);
    };

    view! {
        <li class="card category-card">
            <span class="category-card-icon">
                // Shown as an image, never inlined: it is an uploaded file.
                {match icon {
                    Some(source) => view! { <img src=crate::api::asset(&source) alt="" /> }.into_any(),
                    None => view! { <Icon name="layout-grid" /> }.into_any(),
                }}
            </span>
            <h2>{name}</h2>
            <p>{format::products(count)}</p>
            <RowMenu
                label=label
                edit=Some(format!("/admin/categories/{id}"))
                locked=locked
                remove=remove
            />
        </li>
    }
}
