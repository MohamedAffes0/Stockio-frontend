use leptos::prelude::*;

use super::{account::Account, logo::Logo, search_bar::SearchBar};

#[component]
pub fn Header() -> impl IntoView {
    view! {
        <header class="header">
            <div class="container header-row">
                <Logo />
                <SearchBar />
                <Account />
            </div>
        </header>
    }
}
