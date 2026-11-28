use leptos::prelude::*;

use crate::data::categories::Categories;

/// One box per category. Nothing is shown until they are loaded, and the
/// choices already made are kept.
#[component]
pub fn Interests(chosen: RwSignal<Vec<i32>>) -> impl IntoView {
    let categories = expect_context::<Categories>().0;

    move || {
        let list = categories.get().and_then(Result::ok)?;
        Some(view! {
            <fieldset class="interests">
                <legend>"Centres d'intérêt"</legend>
                {list
                    .into_iter()
                    .map(|category| {
                        let id = category.id;
                        view! {
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=move || chosen.with(|ids| ids.contains(&id))
                                    on:change:target=move |event| {
                                        let checked = event.target().checked();
                                        chosen
                                            .update(|ids| {
                                                ids.retain(|other| *other != id);
                                                if checked {
                                                    ids.push(id);
                                                }
                                            });
                                    }
                                />
                                {category.name}
                            </label>
                        }
                    })
                    .collect_view()}
            </fieldset>
        })
    }
}
