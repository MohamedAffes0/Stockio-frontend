//! `/admin/promotions/nouveau` and `/admin/promotions/:id`: product, discount
//! and days of a promotion.

mod picker;

use leptos::{ev::SubmitEvent, prelude::*};
use leptos_router::hooks::{use_navigate, use_params_map, use_query_map};

use self::picker::ProductPicker;
use super::admin_gate::AdminGate;
use crate::{
    api,
    components::ui::{form_notice::FormNotice, icon::Icon, text_field::TextField},
    data::{
        admin::{
            promotion_form::{self, Chosen, day_text, percent_text},
            promotions::PromotionRow,
        },
        saving::Saving,
    },
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        404 => Some("Cette promotion n'existe plus."),
        422 => Some("Vérifiez le produit, la remise et les jours."),
        _ => None,
    }
}

#[component]
pub fn AdminPromotionFormPage() -> impl IntoView {
    view! {
        <AdminGate>
            <Form />
        </AdminGate>
    }
}

/// What the form starts with, once it is known.
#[derive(Clone)]
struct Start {
    id: Option<i64>,
    chosen: Option<Chosen>,
    percent: String,
    first_day: String,
    last_day: String,
}

impl Start {
    fn blank(chosen: Option<Chosen>) -> Self {
        Self {
            id: None,
            chosen,
            percent: String::new(),
            first_day: String::new(),
            last_day: String::new(),
        }
    }

    fn of(promotion: PromotionRow) -> Self {
        Self {
            id: Some(promotion.id),
            chosen: Some((
                promotion.product_id,
                format!("{} · {}", promotion.product_name, promotion.product_sku),
            )),
            percent: percent_text(&promotion.discount_percent),
            first_day: day_text(&promotion.starts_at),
            last_day: day_text(&promotion.ends_at),
        }
    }
}

async fn start(id: Option<i64>, product: Option<i64>) -> Result<Option<Start>, ()> {
    if let Some(id) = id {
        let found = api::admin::promotions::find(id).await.map_err(|_| ())?;
        return Ok(found.map(Start::of));
    }
    // `?produit=`: the page of a product offers to promote it.
    let chosen = match product {
        Some(id) => api::admin::product_sheet::find(id)
            .await
            .map_err(|_| ())?
            .map(|sheet| (sheet.id, format!("{} · {}", sheet.name, sheet.sku))),
        None => None,
    };
    Ok(Some(Start::blank(chosen)))
}

#[component]
fn Form() -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();
    let id = move || params.with(|params| params.get("id").map(|id| id.parse::<i64>().ok()));
    let product = move || query.with(|query| query.get("produit")?.parse::<i64>().ok());
    let started = LocalResource::new(move || async move {
        match id() {
            // An address with a wrong id is an unknown promotion.
            Some(None) => Ok(None),
            Some(id) => start(id, None).await,
            None => start(None, product()).await,
        }
    });

    move || match started.get() {
        None => view! { <p class="card-note">"Chargement…"</p> }.into_any(),
        Some(Ok(Some(start))) => view! { <PromotionForm start=start /> }.into_any(),
        Some(Ok(None)) => {
            view! { <p class="card-note" role="alert">"Promotion introuvable."</p> }.into_any()
        }
        Some(Err(())) => {
            view! { <p class="card-note" role="alert">"Promotion indisponible."</p> }.into_any()
        }
    }
}

#[component]
fn PromotionForm(start: Start) -> impl IntoView {
    let saving = Saving::new();
    let id = start.id;
    let chosen = RwSignal::new(start.chosen);
    let percent = RwSignal::new(start.percent);
    let first_day = RwSignal::new(start.first_day);
    let last_day = RwSignal::new(start.last_day);
    let navigate = use_navigate();
    let title = if id.is_some() {
        "Modifier la promotion"
    } else {
        "Nouvelle promotion"
    };

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let product = chosen.get_untracked().map(|(id, _)| id);
        let input = promotion_form::build(
            product,
            &percent.get_untracked(),
            &first_day.get_untracked(),
            &last_day.get_untracked(),
        );
        let input = match input {
            Ok(input) => input,
            Err(problem) => return saving.notice.set(Some(Err(problem))),
        };
        let navigate = navigate.clone();
        let task = async move {
            api::admin::promotions::save(id, &input).await?;
            navigate("/admin/promotions", Default::default());
            Ok(())
        };
        saving.run(task, "Promotion enregistrée.", refused);
    };

    view! {
        <div class="admin-page">
            <nav class="admin-crumbs" aria-label="Fil d'Ariane">
                <ol>
                    <li>
                        <a href="/admin/promotions">"Promotions"</a>
                    </li>
                    <li aria-current="page">
                        <Icon name="chevron-right" />
                        {title}
                    </li>
                </ol>
            </nav>
            <header class="admin-page-head">
                <h1>{title}</h1>
            </header>
            <form class="card promotion-form" novalidate on:submit=submit>
                <ProductPicker chosen=chosen />
                <TextField
                    id="promotion-percent"
                    label="Remise (%)"
                    kind="text"
                    autocomplete="off"
                    value=percent
                    hint="Entre 0,01 et 100, deux décimales au plus."
                />
                <TextField
                    id="promotion-first-day"
                    label="Premier jour"
                    kind="date"
                    autocomplete="off"
                    value=first_day
                />
                <TextField
                    id="promotion-last-day"
                    label="Dernier jour (inclus)"
                    kind="date"
                    autocomplete="off"
                    value=last_day
                />
                <FormNotice notice=saving.notice />
                <div class="promotion-form-actions">
                    <a class="button button-outline" href="/admin/promotions">
                        "Annuler"
                    </a>
                    <button type="submit" class="button button-primary" disabled=saving.sending>
                        "Enregistrer"
                    </button>
                </div>
            </form>
        </div>
    }
}
