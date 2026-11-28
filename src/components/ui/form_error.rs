use leptos::prelude::*;

use super::icon::Icon;

/// Why a form was refused; nothing while there is no error.
#[component]
pub fn FormError(error: RwSignal<Option<String>>) -> impl IntoView {
    move || {
        error.get().map(|text| {
            view! {
                <p class="form-error" role="alert">
                    <Icon name="clock" />
                    {text}
                </p>
            }
        })
    }
}
