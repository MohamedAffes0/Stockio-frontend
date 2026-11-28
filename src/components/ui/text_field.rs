use leptos::prelude::*;

/// A required input with its label above.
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
) -> impl IntoView {
    view! {
        <div class="field">
            <label for=id>{label}</label>
            <input id=id name=id type=kind autocomplete=autocomplete required bind:value=value />
        </div>
    }
}
