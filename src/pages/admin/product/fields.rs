//! Fields of the form, bound to one value of the draft.

use leptos::prelude::*;

use super::state::Sheet;
use crate::data::admin::product_form::Draft;

/// Id of the form the fields belong to.
pub const FORM: &str = "product-form";

/// A value of the draft: how to read it and how to write it.
#[derive(Clone, Copy)]
pub struct Part {
    pub get: fn(&Draft) -> &String,
    pub set: fn(&mut Draft) -> &mut String,
}

macro_rules! part {
    ($field:ident) => {
        $crate::pages::admin::product::fields::Part {
            get: |draft| &draft.$field,
            set: |draft| &mut draft.$field,
        }
    };
}
pub(super) use part;

/// A one-line input with its label, and possibly a unit and a hint.
#[component]
pub fn Field(
    sheet: Sheet,
    id: &'static str,
    label: &'static str,
    part: Part,
    #[prop(optional)] unit: Option<&'static str>,
    /// Keyboard offered on phones.
    #[prop(default = "text")]
    keyboard: &'static str,
    #[prop(optional)] readonly: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="field">
            <label for=id>{label}</label>
            <span class="field-box" class:readonly=readonly>
                <input
                    id=id
                    type="text"
                    form=FORM
                    inputmode=keyboard
                    autocomplete="off"
                    readonly=readonly
                    prop:value=move || sheet.draft.with(|draft| (part.get)(draft).clone())
                    on:input=move |event| {
                        let typed = event_target_value(&event);
                        sheet.draft.update(|draft| *(part.set)(draft) = typed);
                    }
                />
                {unit.map(|unit| view! { <span aria-hidden="true">{unit}</span> })}
            </span>
            {children.map(|children| children())}
        </div>
    }
}
