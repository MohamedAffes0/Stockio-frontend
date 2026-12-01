//! The `…` menu of a category: change it, or delete it once it is empty.

use leptos::{ev::FocusEvent, prelude::*};
use web_sys::{EventTarget, Node, wasm_bindgen::JsCast};

use crate::{
    components::ui::icon::Icon,
    data::{admin::categories::in_use, models::Category},
};

/// Whether the focus moves to another element of the menu.
fn stays_inside(event: &FocusEvent) -> bool {
    let node = |target: Option<EventTarget>| target?.dyn_into::<Node>().ok();
    match (node(event.related_target()), node(event.current_target())) {
        (Some(next), Some(menu)) => menu.contains(Some(&next)),
        _ => false,
    }
}

#[component]
pub fn Menu(category: Category, remove: impl Fn() + Copy + Send + Sync + 'static) -> impl IntoView {
    let open = RwSignal::new(false);
    // Deleting asks for a second click.
    let confirming = RwSignal::new(false);
    let close = move || {
        open.set(false);
        confirming.set(false);
    };
    let locked = in_use(&category);
    let id = category.id;
    let name = category.name;
    let label = format!("Actions de {name}");

    view! {
        <div
            class="category-menu"
            on:focusout=move |event| {
                // Focus leaving the menu closes it, as does a click elsewhere.
                if !stays_inside(&event) {
                    close();
                }
            }
            on:keydown=move |event| {
                if event.key() == "Escape" {
                    close();
                }
            }
        >
            <button
                type="button"
                class="category-menu-button"
                aria-label=label
                aria-haspopup="true"
                aria-expanded=move || open.get().to_string()
                on:click=move |_| {
                    confirming.set(false);
                    open.update(|open| *open = !*open);
                }
            >
                <Icon name="ellipsis" />
            </button>
            <Show when=move || open.get()>
                <ul class="category-menu-list">
                    <li>
                        <a href=format!("/admin/categories/{id}")>
                            <Icon name="pencil" />
                            "Modifier"
                        </a>
                    </li>
                    <li>
                        <button
                            type="button"
                            class="danger"
                            disabled=locked
                            title=locked.then_some("Elle contient des produits.")
                            on:click=move |_| {
                                if confirming.get_untracked() {
                                    close();
                                    remove();
                                } else {
                                    confirming.set(true);
                                }
                            }
                        >
                            <Icon name="trash" />
                            {move || if confirming.get() { "Confirmer" } else { "Supprimer" }}
                        </button>
                    </li>
                </ul>
            </Show>
        </div>
    }
}
