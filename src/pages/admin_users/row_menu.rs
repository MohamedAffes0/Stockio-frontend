//! The `…` menu of a user row: edit, activate or deactivate, delete.

use leptos::{ev::FocusEvent, prelude::*};
use web_sys::{EventTarget, Node, wasm_bindgen::JsCast};

use super::ListCtx;
use crate::{api, components::ui::icon::Icon, data::admin::users::UserRow};

fn stays_inside(event: &FocusEvent) -> bool {
    let node = |target: Option<EventTarget>| target?.dyn_into::<Node>().ok();
    match (node(event.related_target()), node(event.current_target())) {
        (Some(next), Some(menu)) => menu.contains(Some(&next)),
        _ => false,
    }
}

fn refused_toggle(status: u16) -> Option<&'static str> {
    match status {
        403 => Some("Impossible de modifier son propre compte."),
        404 => Some("Cet utilisateur n'existe plus."),
        _ => None,
    }
}

fn refused_delete(status: u16) -> Option<&'static str> {
    match status {
        403 => Some("Impossible de supprimer son propre compte."),
        404 => Some("Cet utilisateur n'existe plus."),
        409 => Some("Ce compte a des commandes ou des livraisons."),
        _ => None,
    }
}

#[component]
pub fn UserRowMenu(ctx: ListCtx, user: UserRow) -> impl IntoView {
    let open = RwSignal::new(false);
    let confirming = RwSignal::new(false);
    let close = move || {
        open.set(false);
        confirming.set(false);
    };

    let id = user.id;
    let is_active = user.is_active;
    let label = format!("Actions pour {}", user.full_name);
    let edit_href = format!("/admin/utilisateurs/{id}");

    let toggle = move || {
        let task = async move {
            api::admin::users::set_active(id, !is_active).await?;
            ctx.reload();
            Ok(())
        };
        let msg = if is_active {
            "Compte désactivé."
        } else {
            "Compte activé."
        };
        ctx.saving.run(task, msg, refused_toggle);
        close();
    };

    let remove = move || {
        let task = async move {
            api::admin::users::delete(id).await?;
            ctx.reload();
            Ok(())
        };
        ctx.saving.run(task, "Compte supprimé.", refused_delete);
        close();
    };

    view! {
        <div
            class="row-menu"
            on:focusout=move |event| {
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
                    open.update(|o| *o = !*o);
                }
            >
                <Icon name="ellipsis" />
            </button>
            <Show when=move || open.get()>
                <ul class="row-menu-list">
                    <li>
                        <a href=edit_href.clone()>
                            <Icon name="pencil" />
                            "Modifier"
                        </a>
                    </li>
                    <li>
                        <button type="button" on:click=move |_| toggle()>
                            <Icon name=if is_active { "eye-slash" } else { "eye" } />
                            {if is_active { "Désactiver" } else { "Activer" }}
                        </button>
                    </li>
                    <li>
                        <button
                            type="button"
                            class="danger"
                            on:click=move |_| {
                                if confirming.get_untracked() {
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
