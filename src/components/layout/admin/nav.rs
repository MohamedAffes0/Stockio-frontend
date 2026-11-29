//! Side bar of the administration; on small screens, a top bar opens it.

use leptos::{ev, prelude::*};
use leptos_router::hooks::use_location;

use super::{menu::Menu, profile::Profile};
use crate::components::{layout::logo::Logo, ui::icon::Icon};

#[component]
pub fn AdminNav() -> impl IntoView {
    let open = RwSignal::new(false);
    let path = use_location().pathname;
    // Following a link closes the menu.
    Effect::new(move |_| {
        path.track();
        open.set(false);
    });
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" {
            open.set(false);
        }
    });
    on_cleanup(move || escape.remove());

    view! {
        <header class="admin-bar">
            <button
                type="button"
                aria-label="Ouvrir le menu"
                aria-controls="admin-menu"
                aria-expanded=move || open.get().to_string()
                on:click=move |_| open.set(true)
            >
                <Icon name="menu" />
            </button>
            <Logo />
            <span class="admin-tag">"Admin"</span>
        </header>
        <div class="admin-backdrop" class:open=open on:click=move |_| open.set(false)></div>
        <div id="admin-menu" class="admin-side" class:open=open>
            <div class="admin-brand">
                <Logo />
                <span class="admin-tag">"Admin"</span>
                <button
                    type="button"
                    class="admin-close"
                    aria-label="Fermer le menu"
                    on:click=move |_| open.set(false)
                >
                    <Icon name="x" />
                </button>
            </div>
            // Also closes on the current page, whose address does not change.
            <nav aria-label="Administration" on:click=move |_| open.set(false)>
                <Menu />
            </nav>
            <Profile />
        </div>
    }
}
