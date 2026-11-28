use leptos::prelude::*;
use leptos_router::hooks::use_location;

use super::{
    announcement_bar::AnnouncementBar, bottom_nav::BottomNav, category_nav::CategoryNav,
    footer::Footer, header::Header,
};

#[component]
pub fn SiteLayout(children: Children) -> impl IntoView {
    let path = use_location().pathname;
    // The login page stands alone, without the header and the menus.
    let framed = move || path.get() != "/connexion";

    view! {
        <a class="skip-link" href="#content">
            "Aller au contenu"
        </a>
        <Show when=framed>
            <AnnouncementBar />
            <Header />
            <CategoryNav />
        </Show>
        <main id="content">{children()}</main>
        <Show when=framed>
            <Footer />
            <BottomNav />
        </Show>
    }
}
