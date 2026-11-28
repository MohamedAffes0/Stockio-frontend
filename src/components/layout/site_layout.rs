use leptos::prelude::*;

use super::{
    announcement_bar::AnnouncementBar, bottom_nav::BottomNav, category_nav::CategoryNav,
    footer::Footer, header::Header,
};

#[component]
pub fn SiteLayout(children: Children) -> impl IntoView {
    view! {
        <a class="skip-link" href="#content">
            "Aller au contenu"
        </a>
        <AnnouncementBar />
        <Header />
        <CategoryNav />
        <main id="content">{children()}</main>
        <Footer />
        <BottomNav />
    }
}
