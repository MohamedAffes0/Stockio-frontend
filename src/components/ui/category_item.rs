use leptos::prelude::*;

use super::icon::Icon;
use crate::data::{models::Category, shop::links};

#[component]
pub fn CategoryItem(category: Category) -> impl IntoView {
    let href = links::category(&category.name);

    view! {
        <a class="category-item" href=href>
            <span class="category-icon">
                // Shown as an image, never inlined: it is an uploaded file.
                {match category.icon {
                    Some(source) => view! { <img src=crate::api::asset(&source) alt="" /> }.into_any(),
                    None => view! { <Icon name="layout-grid" /> }.into_any(),
                }}
            </span>
            <span>{category.name}</span>
        </a>
    }
}
