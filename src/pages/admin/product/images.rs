//! Photos of the product: sent as soon as chosen, removed after a confirmation.

use leptos::{ev::Event, prelude::*};
use web_sys::{File, HtmlInputElement};

use super::state::Sheet;
use crate::{
    api,
    components::ui::{form_notice::FormNotice, icon::Icon},
    data::saving::Saving,
};

/// Limits of the backend.
const MAX_IMAGES: usize = 10;
const MAX_BYTES: f64 = 5.0 * 1024.0 * 1024.0;

fn refused(status: u16) -> Option<&'static str> {
    match status {
        413 => Some("Un fichier dépasse 5 Mo."),
        422 => Some("Fichier illisible, ou plus de 10 images."),
        404 => Some("Ce produit ou cette image n'existe plus."),
        _ => None,
    }
}

/// The chosen files; the field is emptied so that they can be chosen again.
fn chosen(event: &Event) -> Vec<File> {
    let input: HtmlInputElement = event_target(event);
    let files = input.files().map_or_else(Vec::new, |list| {
        (0..list.length()).filter_map(|at| list.get(at)).collect()
    });
    input.set_value("");
    files
}

#[component]
pub fn Images(sheet: Sheet) -> impl IntoView {
    let saving = Saving::new();
    // The image whose removal waits for its confirmation.
    let removing = RwSignal::new(None::<String>);
    let images = Memo::new(move |_| sheet.saved.get().map_or_else(Vec::new, |p| p.images));
    let Some(id) = sheet.id else {
        return ().into_any();
    };

    let upload = move |event: Event| {
        let files = chosen(&event);
        if files.is_empty() {
            return;
        }
        if images.with_untracked(Vec::len) + files.len() > MAX_IMAGES {
            return saving
                .notice
                .set(Some(Err("Un produit a 10 images au plus.")));
        }
        if files.iter().any(|file| file.size() > MAX_BYTES) {
            return saving.notice.set(Some(Err("Un fichier dépasse 5 Mo.")));
        }
        let task = async move {
            let all = api::admin::product_images::upload(id, &files).await?;
            sheet.change(|product| product.images = all);
            Ok(())
        };
        saving.run(task, "Images ajoutées.", refused);
    };
    let remove = move |url: String| {
        removing.set(None);
        let task = async move {
            api::admin::product_images::delete(id, &url).await?;
            sheet.change(|product| product.images.retain(|image| *image != url));
            Ok(())
        };
        saving.run(task, "Image supprimée.", refused);
    };

    view! {
        <section class="card sheet-card" aria-labelledby="sheet-images">
            <div>
                <h2 id="sheet-images">"Images"</h2>
                <p class="sheet-note">"Compressées automatiquement en WebP"</p>
            </div>
            <ul class="sheet-images">
                {move || {
                    images
                        .get()
                        .into_iter()
                        .enumerate()
                        .map(|(at, url)| {
                            let number = at + 1;
                            let url = StoredValue::new(url);
                            let asked = Memo::new(move |_| {
                                removing.with(|asked| asked.as_ref() == Some(&url.get_value()))
                            });
                            let click = move |_| {
                                if asked.get_untracked() {
                                    remove(url.get_value());
                                } else {
                                    removing.set(Some(url.get_value()));
                                }
                            };
                            let label = move || {
                                if asked.get() {
                                    format!("Confirmer la suppression de l'image {number}")
                                } else {
                                    format!("Supprimer l'image {number}")
                                }
                            };
                            view! {
                                <li>
                                    <img src=crate::api::asset(&url.get_value()) alt=format!("Image {number}") />
                                    <button
                                        type="button"
                                        class:confirm=asked
                                        aria-label=label
                                        disabled=saving.sending
                                        on:click=click
                                        on:blur=move |_| removing.set(None)
                                    >
                                        {move || if asked.get() { "Supprimer ?" } else { "×" }}
                                    </button>
                                </li>
                            }
                        })
                        .collect_view()
                }}
                {move || {
                    (images.with(Vec::len) < MAX_IMAGES)
                        .then(|| {
                            view! {
                                <li class="image-add">
                                    <label>
                                        <Icon name="plus" />
                                        <strong>
                                            {move || {
                                                if saving.sending.get() {
                                                    "Envoi en cours…"
                                                } else {
                                                    "Ajouter une image"
                                                }
                                            }}
                                        </strong>
                                        <span>"JPG, PNG ou WebP"</span>
                                        <input
                                            class="visually-hidden"
                                            type="file"
                                            accept="image/jpeg,image/png,image/webp,image/gif"
                                            multiple
                                            disabled=saving.sending
                                            on:change=upload
                                        />
                                    </label>
                                </li>
                            }
                        })
                }}
            </ul>
            <FormNotice notice=saving.notice />
        </section>
    }
    .into_any()
}
