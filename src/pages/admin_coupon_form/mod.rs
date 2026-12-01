//! `/admin/coupons/nouveau` and `/admin/coupons/:id`: code, discount, dates.

mod picker;

use leptos::{ev::SubmitEvent, prelude::*};
use leptos_router::hooks::{use_navigate, use_params_map};

use self::picker::{ChosenClient, ClientPicker};
use super::admin_gate::AdminGate;
use crate::{
    api,
    components::ui::{form_notice::FormNotice, icon::Icon, text_field::TextField},
    data::{
        admin::{
            coupon_form::{self, amount_text, day_text, percent_text},
            coupons::CouponRow,
        },
        saving::Saving,
    },
};

fn refused(status: u16) -> Option<&'static str> {
    match status {
        404 => Some("Ce coupon n'existe plus."),
        409 => Some("Ce code est déjà utilisé."),
        422 => Some("Vérifiez le code, la remise et les dates."),
        _ => None,
    }
}

#[component]
pub fn AdminCouponFormPage() -> impl IntoView {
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
    code: String,
    percent: String,
    minimum: String,
    first_day: String,
    last_day: String,
    /// Pre-selected client for editing a personal coupon.
    chosen_client: Option<ChosenClient>,
}

impl Start {
    fn blank() -> Self {
        Self {
            id: None,
            code: String::new(),
            percent: String::new(),
            minimum: String::new(),
            first_day: String::new(),
            last_day: String::new(),
            chosen_client: None,
        }
    }

    fn of(coupon: CouponRow) -> Self {
        // The client name comes from `client_name` when available.
        let chosen_client = coupon.client_id.map(|id| {
            let label = match coupon.client_name {
                Some(ref name) => format!("{name} · client #{id}"),
                None => format!("Client #{id}"),
            };
            (id, label)
        });
        Self {
            id: Some(coupon.id),
            code: coupon.code,
            percent: percent_text(&coupon.discount_percent),
            minimum: amount_text(&coupon.min_order_amount),
            first_day: day_text(&coupon.starts_at),
            last_day: day_text(&coupon.ends_at),
            chosen_client,
        }
    }
}

async fn start(id: Option<i64>) -> Result<Option<Start>, ()> {
    let Some(id) = id else {
        return Ok(Some(Start::blank()));
    };
    let found = api::admin::coupons::find(id).await.map_err(|_| ())?;
    Ok(found.map(Start::of))
}

#[component]
fn Form() -> impl IntoView {
    let params = use_params_map();
    let id = move || params.with(|p| p.get("id").map(|id| id.parse::<i64>().ok()));
    let started = LocalResource::new(move || async move {
        match id() {
            Some(None) => Ok(None),
            Some(id) => start(id).await,
            None => start(None).await,
        }
    });

    move || match started.get() {
        None => view! { <p class="card-note">"Chargement…"</p> }.into_any(),
        Some(Ok(Some(start))) => view! { <CouponForm start=start /> }.into_any(),
        Some(Ok(None)) => {
            view! { <p class="card-note" role="alert">"Coupon introuvable."</p> }.into_any()
        }
        Some(Err(())) => {
            view! { <p class="card-note" role="alert">"Coupon indisponible."</p> }.into_any()
        }
    }
}

#[component]
fn CouponForm(start: Start) -> impl IntoView {
    let saving = Saving::new();
    let id = start.id;
    let chosen_client = RwSignal::new(start.chosen_client);
    let code = RwSignal::new(start.code);
    let percent = RwSignal::new(start.percent);
    let minimum = RwSignal::new(start.minimum);
    let first_day = RwSignal::new(start.first_day);
    let last_day = RwSignal::new(start.last_day);
    let navigate = use_navigate();
    let title = if id.is_some() {
        "Modifier le coupon"
    } else {
        "Nouveau coupon"
    };

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let mut input = match coupon_form::build(
            &code.get_untracked(),
            &percent.get_untracked(),
            &minimum.get_untracked(),
            &first_day.get_untracked(),
            &last_day.get_untracked(),
        ) {
            Ok(input) => input,
            Err(problem) => return saving.notice.set(Some(Err(problem))),
        };
        // Set the client_id from the picker (None = general coupon).
        input.client_id = chosen_client.get_untracked().map(|(id, _)| id);
        let navigate = navigate.clone();
        let task = async move {
            api::admin::coupons::save(id, &input).await?;
            navigate("/admin/coupons", Default::default());
            Ok(())
        };
        saving.run(task, "Coupon enregistré.", refused);
    };

    view! {
        <div class="admin-page">
            <nav class="admin-crumbs" aria-label="Fil d'Ariane">
                <ol>
                    <li>
                        <a href="/admin/coupons">"Coupons"</a>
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
            <form class="card coupon-form" novalidate on:submit=submit>
                <ClientPicker chosen=chosen_client />
                <TextField
                    id="coupon-code"
                    label="Code"
                    kind="text"
                    autocomplete="off"
                    value=code
                    hint="Lettres majuscules, chiffres, « - » ou « _ », 32 caractères au plus."
                />
                <TextField
                    id="coupon-percent"
                    label="Remise (%)"
                    kind="text"
                    autocomplete="off"
                    value=percent
                    hint="Entre 0,01 et 100, deux décimales au plus."
                />
                <TextField
                    id="coupon-minimum"
                    label="Minimum (TND)"
                    kind="text"
                    autocomplete="off"
                    value=minimum
                    optional=true
                    hint="Montant après promotions. Laisser vide pour aucun minimum."
                />
                <TextField
                    id="coupon-first-day"
                    label="Premier jour"
                    kind="date"
                    autocomplete="off"
                    value=first_day
                />
                <TextField
                    id="coupon-last-day"
                    label="Dernier jour (inclus)"
                    kind="date"
                    autocomplete="off"
                    value=last_day
                />
                <FormNotice notice=saving.notice />
                <div class="promotion-form-actions">
                    <a class="button button-outline" href="/admin/coupons">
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
