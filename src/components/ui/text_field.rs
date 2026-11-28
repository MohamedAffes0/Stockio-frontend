use leptos::prelude::*;

/// An input with its label above and, if any, a hint below. Required unless
/// `optional`.
#[component]
pub fn TextField(
    /// Id and name of the input.
    id: &'static str,
    label: &'static str,
    /// HTML input type.
    kind: &'static str,
    /// Lets the browser fill the field.
    autocomplete: &'static str,
    value: RwSignal<String>,
    #[prop(optional)] optional: bool,
    #[prop(optional, into)] hint: Option<&'static str>,
    /// Shorter values are refused by the browser.
    #[prop(optional, into)]
    min_length: Option<u32>,
) -> impl IntoView {
    let hint_id = hint.map(|_| format!("{id}-hint"));

    view! {
        <div class="field">
            <label for=id>{label}</label>
            <input
                id=id
                name=id
                type=kind
                autocomplete=autocomplete
                required=!optional
                minlength=min_length
                aria-describedby=hint_id.clone()
                bind:value=value
            />
            {hint.map(|hint| view! { <p class="field-hint" id=hint_id>{hint}</p> })}
        </div>
    }
}
