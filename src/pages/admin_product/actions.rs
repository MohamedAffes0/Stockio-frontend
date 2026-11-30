//! Creating or saving the product.

use leptos::{ev::SubmitEvent, prelude::*};
use leptos_router::{NavigateOptions, hooks::use_navigate};

use super::state::Sheet;
use crate::api;

fn refused(status: u16) -> Option<&'static str> {
    match status {
        409 => Some("Cette référence est déjà utilisée par un autre produit."),
        404 => Some("Ce produit n'existe plus."),
        422 => Some("Une des valeurs est refusée. Vérifiez les champs."),
        _ => None,
    }
}

pub fn save(sheet: Sheet, event: &SubmitEvent) {
    event.prevent_default();
    sheet.saving.notice.set(None);
    let input = sheet
        .draft
        .with_untracked(|draft| draft.input(sheet.creating()));
    let input = match input {
        Ok(input) => input,
        Err(wrong) => return sheet.wrong.set(Some(wrong.to_owned())),
    };
    sheet.wrong.set(None);

    match sheet.id {
        Some(id) => {
            let task = async move {
                let saved = api::admin::product_sheet::update(id, &input).await?;
                // The form shows the values as the backend keeps them.
                sheet.draft.try_set(saved.draft());
                sheet.saved.try_set(Some(saved));
                sheet.menu.notify();
                Ok(())
            };
            sheet.saving.run(task, "Produit enregistré.", refused);
        }
        None => {
            let navigate = use_navigate();
            let task = async move {
                let created = api::admin::product_sheet::create(&input).await?;
                sheet.menu.notify();
                let path = format!("/admin/produits/{}?cree=1", created.id);
                // Going back must not offer to create it a second time.
                let options = NavigateOptions {
                    replace: true,
                    ..Default::default()
                };
                navigate(&path, options);
                Ok(())
            };
            sheet.saving.run(task, "Produit créé.", refused);
        }
    }
}
