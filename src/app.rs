//! Routes of the application, all drawn inside the site layout.

use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

use crate::{
    components::layout::site_layout::SiteLayout,
    data::categories::Categories,
    pages::{coming_soon::ComingSoonPage, home::HomePage},
};

#[component]
pub fn App() -> impl IntoView {
    provide_context(Categories::load());

    view! {
        <Router>
            <SiteLayout>
                <Routes fallback=ComingSoonPage>
                    <Route path=path!("/") view=HomePage />
                </Routes>
            </SiteLayout>
        </Router>
    }
}
