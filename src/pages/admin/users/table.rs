//! The users table.

use leptos::prelude::*;

use super::{ListCtx, row::UserTableRow};
use crate::data::admin::users::UserRow;

#[component]
pub fn UserTable(ctx: ListCtx, items: Vec<UserRow>) -> impl IntoView {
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
                    .map(|user| view! { <UserTableRow ctx=ctx user=user /> })
                    .collect_view()}
            </tbody>
        </table>
    }
}
