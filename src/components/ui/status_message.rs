use leptos::prelude::*;

/// Said in place of content that is loading, missing or could not be read.
#[component]
pub fn StatusMessage(
    text: &'static str,
    /// Offers to try again.
    #[prop(optional, into)]
    retry: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <div class="status-message" role="status">
            <p>{text}</p>
            {retry
                .map(|retry| {
                    view! {
                        <button type="button" class="button button-outline" on:click=move |_| retry.run(())>
                            "Réessayer"
                        </button>
                    }
                })}
        </div>
    }
}
