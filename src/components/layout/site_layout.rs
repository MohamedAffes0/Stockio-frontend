use leptos::prelude::*;
use leptos_router::hooks::use_location;

use super::{
    access, admin::nav::AdminNav, announcement_bar::AnnouncementBar, bottom_nav::BottomNav,
    carrier::nav::CarrierNav, category_nav::CategoryNav, footer::Footer, header::Header,
};
use crate::data::session::Session;

#[component]
pub fn SiteLayout(children: Children) -> impl IntoView {
    let path = use_location().pathname;
    access::guard(path);
    let session = expect_context::<Session>();
    let is_admin = Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "admin"));
    let is_carrier = Memo::new(move |_| {
        session
            .user
            .get()
            .is_some_and(|user| user.role == "carrier")
    });
    // The login and signup pages stand alone, without the header and the menus.
    let standalone = move || matches!(path.get().as_str(), "/connexion" | "/inscription");
    // The menu of the administration replaces those of the shop.
    let framed = move || {
        !standalone()
            && !is_admin.get()
            && !is_carrier.get()
            && !access::is_administration(&path.get())
            && !access::is_carrier_space(&path.get())
    };
    let administrating = move || !standalone() && is_admin.get();
    let delivering = move || !standalone() && is_carrier.get();

    view! {
        <a class="skip-link" href="#content">
            "Aller au contenu"
        </a>
        <Show when=framed>
            <AnnouncementBar />
            <Header />
            <CategoryNav />
        </Show>
        <Show when=administrating>
            <AdminNav />
        </Show>
        <Show when=delivering>
            <CarrierNav />
        </Show>
        <main id="content" class:admin-shell=administrating>
            {children()}
        </main>
        <Show when=framed>
            <Footer />
            <BottomNav />
        </Show>
    }
}
