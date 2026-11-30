//! Cancelling an order that has not left yet, asked twice.

use leptos::prelude::*;

use crate::{api, components::ui::form_notice::FormNotice, data::saving::Saving};

fn refused(status: u16) -> Option<&'static str> {
    (status == 409).then_some("Cette commande ne peut plus être annulée.")
}

#[component]
pub fn Cancel(
    order_id: i64,
    /// Called once the order is cancelled.
    #[prop(into)]
    cancelled: Callback<()>,
    /// Text of the first button.
    label: &'static str,
    /// Class of the block, which each page styles its own way.
    class: &'static str,
) -> impl IntoView {
    let saving = Saving::new();
    let asked = RwSignal::new(false);
    let confirm = move |_| {
        let task = async move {
            api::shop::orders::cancel(order_id).await?;
            cancelled.run(());
            Ok(())
        };
        saving.run(task, "Commande annulée.", refused);
    };

    view! {
        <div class=class>
            {move || match asked.get() {
                false => {
                    view! {
                        <button type="button" on:click=move |_| asked.set(true)>
                            {label}
                        </button>
                    }
                        .into_any()
                }
                true => {
                    view! {
                        <p>"Annuler cette commande ?"</p>
                        <button type="button" disabled=move || saving.sending.get() on:click=confirm>
                            "Oui, annuler"
                        </button>
                        <button type="button" class="keep" on:click=move |_| asked.set(false)>
                            "Non, la garder"
                        </button>
                    }
                        .into_any()
                }
            }}
            <FormNotice notice=saving.notice />
        </div>
    }
}
