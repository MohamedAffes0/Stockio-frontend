//! One category: its icon, its name and how many products it holds.

use leptos::prelude::*;

use super::{Reload, menu::Menu};
use crate::{
    api, components::ui::icon::Icon, data::models::Category, data::saving::Saving, format,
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
                    Some(source) => view! { <img src=source alt="" /> }.into_any(),
                    None => view! { <Icon name="layout-grid" /> }.into_any(),
                }}
            </span>
            <h2>{name}</h2>
            <p>{format::products(count)}</p>
            <Menu category=category remove=remove />
        </li>
    }
}
