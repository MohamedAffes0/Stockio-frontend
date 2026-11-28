use leptos::prelude::*;

/// Title of a section, with an optional subtitle and an action on the right.
#[component]
pub fn SectionHeader(
    /// Id of the title, to label the section.
    id: &'static str,
    #[prop(into)] title: String,
    #[prop(optional, into)] subtitle: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="section-header">
            <div>
                <h2 id=id>{title}</h2>
                {subtitle.map(|text| view! { <p class="section-subtitle">{text}</p> })}
            </div>
            {children.map(|children| view! { <div class="section-action">{children()}</div> })}
        </div>
    }
}
