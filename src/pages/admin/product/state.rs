//! What the parts of the sheet share.

use leptos::prelude::*;

use crate::data::{
    admin::{changes::AdminChanges, product_form::Draft, product_sheet::ProductSheet},
    saving::Saving,
};

#[derive(Clone, Copy)]
pub struct Sheet {
    /// `None` while creating.
    pub id: Option<i64>,
    /// The product as last saved, `None` while creating.
    pub saved: RwSignal<Option<ProductSheet>>,
    /// The fields as typed.
    pub draft: RwSignal<Draft>,
    /// Saving of the form.
    pub saving: Saving,
    /// A field the form refuses, said before anything is sent.
    pub wrong: RwSignal<Option<String>>,
    pub menu: AdminChanges,
}

impl Sheet {
    pub fn new(product: Option<ProductSheet>, created: bool) -> Self {
        let saving = Saving::new();
        if created {
            saving
                .notice
                .set(Some(Ok("Produit créé. Vous pouvez ajouter ses images.")));
        }
        let draft = product
            .as_ref()
            .map_or_else(Draft::new, ProductSheet::draft);
        Self {
            id: product.as_ref().map(|product| product.id),
            saved: RwSignal::new(product),
            draft: RwSignal::new(draft),
            saving,
            wrong: RwSignal::new(None),
            menu: expect_context::<AdminChanges>(),
        }
    }

    pub fn creating(self) -> bool {
        self.id.is_none()
    }

    /// Changes part of the saved product, keeping what is being typed.
    pub fn change(self, change: impl FnOnce(&mut ProductSheet)) {
        self.saved.try_update(|saved| {
            if let Some(product) = saved {
                change(product);
            }
        });
    }
}
