use leptos::prelude::*;

#[derive(Clone, Copy)]
pub enum ButtonStyle {
    Primary,
    Outline,
}

/// A link that looks like a button.
#[component]
pub fn ButtonLink(href: &'static str, style: ButtonStyle, children: Children) -> impl IntoView {
    let class = match style {
        ButtonStyle::Primary => "button button-primary",
        ButtonStyle::Outline => "button button-outline",
    };

    view! {
        <a class=class href=href>
            {children()}
        </a>
    }
}
