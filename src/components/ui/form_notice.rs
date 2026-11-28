use leptos::prelude::*;

use super::icon::Icon;

/// How the last save went: what succeeded, or why it was refused.
pub type Notice = Option<Result<&'static str, &'static str>>;

/// Nothing is shown before a save.
#[component]
pub fn FormNotice(notice: RwSignal<Notice>) -> impl IntoView {
    move || {
        notice.get().map(|outcome| {
            let (class, role, icon, text) = match outcome {
                Ok(text) => ("form-success", "status", "check", text),
                Err(text) => ("form-error", "alert", "clock", text),
            };
            view! {
                <p class=class role=role>
                    <Icon name=icon />
                    {text}
                </p>
            }
        })
    }
}
