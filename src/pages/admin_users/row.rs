//! One row of the users table.

use leptos::prelude::*;

use super::{ListCtx, row_menu::UserRowMenu};
use crate::data::admin::users::{UserRole, UserRow};

#[component]
pub fn UserTableRow(ctx: ListCtx, user: UserRow) -> impl IntoView {
    let contact = user.contact();
    let initials = user.initials();
    let color = user.color_index();
    let role = UserRole::from_str(&user.role);
    let is_active = user.is_active;

    view! {
        <tr class=if !is_active { "user-row-inactive" } else { "" }>
            <td class="user-ident">
                <div class="user-ident-inner">
                    <span class="user-avatar" data-color=color.to_string() aria-hidden="true">
                        {initials}
                    </span>
                    <span class="user-ident-text">
                        <strong>{user.full_name.clone()}</strong>
                        <span>{user.email.clone()}</span>
                    </span>
                </div>
            </td>
            <td data-name="Rôle">
                <div class="user-badges">
                    {role
                        .map(|r| {
                            view! {
                                <span class=format!("user-role {}", r.badge_class())>
                                    {r.badge_label()}
                                </span>
                            }
                        })}
                    {(!is_active)
                        .then(|| {
                            view! { <span class="user-role user-role-inactive">"Inactif"</span> }
                        })}
                </div>
            </td>
            <td data-name="Téléphone ou société" class="user-contact">
                {contact}
            </td>
            <td class="user-table-actions">
                <UserRowMenu ctx=ctx user=user />
            </td>
        </tr>
    }
}
