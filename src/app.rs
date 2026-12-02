//! Routes of the application, drawn inside the site layout.

use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

use crate::{
    components::layout::site_layout::SiteLayout,
    data::{
        admin::changes::AdminChanges, categories::Categories, session::Session,
        shop::shopper::Shopper,
    },
    pages::{
        account::AccountPage,
        admin::{
            alerts::AdminAlertsPage, carrier_form::AdminCarrierFormPage,
            carriers::AdminCarriersPage, categories::AdminCategoriesPage,
            category_form::AdminCategoryFormPage, coupon_form::AdminCouponFormPage,
            coupons::AdminCouponsPage, dashboard::DashboardPage, deliveries::AdminDeliveriesPage,
            forecasts::AdminForecastsPage, order::AdminOrderPage, orders::AdminOrdersPage,
            product::AdminProductPage, products::AdminProductsPage,
            promotion_form::AdminPromotionFormPage, promotions::AdminPromotionsPage,
            targeting::AdminTargetingPage, user_form::AdminUserFormPage, users::AdminUsersPage,
        },
        auth::{login::LoginPage, register::RegisterPage},
        carrier::{CarrierDeliveryPage, CarrierHistoryPage, CarrierTourPage},
        purchase::{
            cart::CartPage, checkout::CheckoutPage, confirmation::ConfirmationPage,
            order::OrderPage, orders::OrdersPage,
        },
        shop::{
            catalog::CatalogPage, coupons::CouponsPage, help::HelpPage, home::HomePage,
            product::ProductPage, promotions::PromotionsPage,
        },
    },
};

#[component]
pub fn App() -> impl IntoView {
    provide_context(Categories::load());
    let session = Session::restore();
    provide_context(session);
    provide_context(Shopper::load(session));
    provide_context(AdminChanges::new());

    view! {
        <Router>
            <SiteLayout>
                <Routes fallback=|| {
                    view! {
                        <section class="container coming-soon">
                            <h1>"Page introuvable"</h1>
                            <a href="/">"Retour à l'accueil"</a>
                        </section>
                    }
                }>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/panier") view=CartPage />
                    <Route path=path!("/catalogue") view=CatalogPage />
                    <Route path=path!("/promotions") view=PromotionsPage />
                    <Route path=path!("/coupons") view=CouponsPage />
                    <Route path=path!("/aide/contact") view=HelpPage />
                    <Route path=path!("/commandes") view=OrdersPage />
                    <Route path=path!("/commandes/:id") view=OrderPage />
                    <Route path=path!("/commande") view=CheckoutPage />
                    <Route path=path!("/commande/:id") view=ConfirmationPage />
                    <Route path=path!("/connexion") view=LoginPage />
                    <Route path=path!("/inscription") view=RegisterPage />
                    <Route path=path!("/compte") view=AccountPage />
                    <Route path=path!("/admin") view=DashboardPage />
                    <Route path=path!("/admin/alertes") view=AdminAlertsPage />
                    <Route path=path!("/admin/previsions") view=AdminForecastsPage />
                    <Route path=path!("/admin/ciblage") view=AdminTargetingPage />
                    <Route path=path!("/admin/livraisons") view=AdminDeliveriesPage />
                    <Route path=path!("/livreur") view=CarrierTourPage />
                    <Route path=path!("/livreur/livraison/:id") view=CarrierDeliveryPage />
                    <Route path=path!("/livreur/historique") view=CarrierHistoryPage />
                    <Route path=path!("/livreur/profil") view=AccountPage />
                    <Route path=path!("/admin/livreurs") view=AdminCarriersPage />
                    <Route path=path!("/admin/livreurs/nouveau") view=AdminCarrierFormPage />
                    <Route path=path!("/admin/promotions") view=AdminPromotionsPage />
                    <Route path=path!("/admin/promotions/nouveau") view=AdminPromotionFormPage />
                    <Route path=path!("/admin/promotions/:id") view=AdminPromotionFormPage />
                    <Route path=path!("/admin/coupons") view=AdminCouponsPage />
                    <Route path=path!("/admin/coupons/nouveau") view=AdminCouponFormPage />
                    <Route path=path!("/admin/coupons/:id") view=AdminCouponFormPage />
                    <Route path=path!("/admin/categories") view=AdminCategoriesPage />
                    <Route path=path!("/admin/categories/nouveau") view=AdminCategoryFormPage />
                    <Route path=path!("/admin/categories/:id") view=AdminCategoryFormPage />
                    <Route path=path!("/admin/utilisateurs") view=AdminUsersPage />
                    <Route path=path!("/admin/utilisateurs/nouveau") view=AdminUserFormPage />
                    <Route path=path!("/admin/utilisateurs/:id") view=AdminUserFormPage />
                    <Route path=path!("/admin/commandes") view=AdminOrdersPage />
                    <Route path=path!("/admin/commandes/:id") view=AdminOrderPage />
                    <Route path=path!("/admin/produits") view=AdminProductsPage />
                    <Route path=path!("/admin/produits/nouveau") view=AdminProductPage />
                    <Route path=path!("/admin/produits/:id") view=AdminProductPage />
                    <Route path=path!("/produits/:id") view=ProductPage />
                </Routes>
            </SiteLayout>
        </Router>
    }
}
