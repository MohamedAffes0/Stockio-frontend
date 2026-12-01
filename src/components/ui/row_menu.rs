//! The `…` menu of a row or a card: change it, delete it with a second click.

use leptos::{ev::FocusEvent, prelude::*};
use web_sys::{EventTarget, Node, wasm_bindgen::JsCast};

use super::icon::Icon;

/// Whether the focus moves to another element of the menu.
fn stays_inside(event: &FocusEvent) -> bool {
    let node = |target: Option<EventTarget>| target?.dyn_into::<Node>().ok();
    match (node(event.related_target()), node(event.current_target())) {
        (Some(next), Some(menu)) => menu.contains(Some(&next)),
        _ => false,
    }
}

#[component]
pub fn RowMenu(
    /// Said to screen readers: what the menu acts on.
    label: String,
    /// Page where the row is changed, if there is one.
    #[prop(into, default = None)]
    edit: Option<String>,
    /// Why the row cannot be deleted, if it cannot.
    #[prop(into, default = None)]
    locked: Option<&'static str>,
    remove: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let open = RwSignal::new(false);
    // Deleting asks for a second click.
    let confirming = RwSignal::new(false);
    let close = move || {
        open.set(false);
        confirming.set(false);
    };

    view! {
        <div
            class="row-menu"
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
                class="row-menu-button"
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
                <ul class="row-menu-list">
                    {edit
                        .clone()
                        .map(|address| {
                            view! {
                                <li>
                                    <a href=address>
                                        <Icon name="pencil" />
                                        "Modifier"
                                    </a>
                                </li>
                            }
                        })}
                    <li>
                        <button
                            type="button"
                            class="danger"
                            disabled=locked.is_some()
                            title=locked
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
