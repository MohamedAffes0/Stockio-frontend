use leptos::prelude::*;

use crate::components::ui::icon::Icon;

/// The chosen picture, with thumbnails when there are several.
#[component]
pub fn Gallery(images: Vec<String>, name: String) -> impl IntoView {
    let chosen = RwSignal::new(0_usize);
    let several = images.len() > 1;
    let thumbnails = images.clone();

    view! {
        <div class="gallery">
            <div class="gallery-main">
                {if images.is_empty() {
                    view! { <span class="image-placeholder"><Icon name="image" /></span> }.into_any()
                } else {
                    view! { <img src=move || images.get(chosen.get()).map(|image| crate::api::asset(&image)) alt=name /> }.into_any()
                }}
            </div>
            {several
                .then(|| {
                    view! {
                        <ul class="gallery-thumbnails">
                            {thumbnails
                                .into_iter()
                                .enumerate()
                                .map(|(index, source)| {
                                    view! {
                                        <li>
                                            <button
                                                type="button"
                                                aria-label=format!("Photo {}", index + 1)
                                                aria-pressed=move || (chosen.get() == index).to_string()
                                                on:click=move |_| chosen.set(index)
                                            >
                                                <img src=crate::api::asset(&source) alt="" />
                                            </button>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    }
                })}
        </div>
    }
}
