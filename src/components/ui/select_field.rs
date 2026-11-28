use leptos::prelude::*;

/// An optional choice with its label above. The empty value means no answer.
#[component]
pub fn SelectField(
    /// Id and name of the list.
    id: &'static str,
    label: &'static str,
    /// Value sent and label shown.
    options: Vec<(String, String)>,
    value: RwSignal<String>,
) -> impl IntoView {
    view! {
        <div class="field">
            <label for=id>{label}</label>
            <select id=id name=id on:change:target=move |event| value.set(event.target().value())>
                <option value="">"Non précisé"</option>
                {options
                    .into_iter()
                    .map(|(option, text)| {
                        let selected = value.get_untracked() == option;
                        view! {
                            <option value=option selected=selected>
                                {text}
                            </option>
                        }
                    })
                    .collect_view()}
            </select>
        </div>
    }
}
