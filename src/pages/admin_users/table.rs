//! The users table.

use leptos::prelude::*;

use crate::{
    components::ui::icon::Icon,
    data::admin::users::{UserRole, UserRow},
};

#[component]
pub fn UserTable(items: Vec<UserRow>) -> impl IntoView {
    view! {
        <table class="user-table">
            <thead>
                <tr>
                    <th scope="col">"Utilisateur"</th>
                    <th scope="col">"Rôle"</th>
                    <th scope="col">"Téléphone ou société"</th>
                    <th scope="col" class="user-table-actions"></th>
                </tr>
            </thead>
            <tbody>
                {items
                    .into_iter()
                    .map(|user| {
                        let contact = user.contact();
                        let initials = user.initials();
                        let color = user.color_index();
                        let role = UserRole::from_str(&user.role);
                        let full_name = user.full_name.clone();
                        view! {
                            <tr>
                                <td class="user-ident">
                                    <div class="user-ident-inner">
                                        <span
                                            class="user-avatar"
                                            data-color=color.to_string()
                                            aria-hidden="true"
                                        >
                                            {initials}
                                        </span>
                                        <span class="user-ident-text">
                                            <strong>{user.full_name}</strong>
                                            <span>{user.email}</span>
                                        </span>
                                    </div>
                                </td>
                                <td data-name="Rôle">
                                    {role
                                        .map(|r| {
                                            view! {
                                                <span class=format!(
                                                    "user-role {}",
                                                    r.badge_class(),
                                                )>{r.badge_label()}</span>
                                            }
                                        })}
                                </td>
                                <td data-name="Téléphone ou société" class="user-contact">
                                    {contact}
                                </td>
                                <td class="user-table-actions">
                                    <div class="row-menu">
                                        <button
                                            type="button"
                                            class="row-menu-button"
                                            aria-label=format!("Actions pour {}", full_name)
                                        >
                                            <Icon name="ellipsis" />
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        }
                    })
                    .collect_view()}
            </tbody>
        </table>
    }
}
