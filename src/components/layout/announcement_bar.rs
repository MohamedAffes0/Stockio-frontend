use leptos::prelude::*;

use crate::components::ui::icon::Icon;

#[component]
pub fn AnnouncementBar() -> impl IntoView {
    view! {
        <div class="announcement">
            <Icon name="truck" />
            <span>"Paiement à la livraison dans les 24 gouvernorats"</span>
        </div>
    }
}
