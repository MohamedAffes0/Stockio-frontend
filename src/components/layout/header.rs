use leptos::prelude::*;

use super::{logo::Logo, search_bar::SearchBar};
use crate::components::ui::icon::Icon;

#[component]
pub fn Header() -> impl IntoView {
    view! {
        <header class="header">
            <div class="container header-row">
                <Logo />
                <SearchBar />
                <a class="header-account" href="/connexion" aria-label="Se connecter">
                    <Icon name="user" />
                    <strong>"Se connecter"</strong>
                </a>
            </div>
        </header>
    }
}
