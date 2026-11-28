use leptos::prelude::*;

use super::logo::Logo;

type Link = (&'static str, &'static str);

const SHOP: &[Link] = &[
    ("Toutes les catégories", "/catalogue"),
    ("Promotions", "/promotions"),
];
const ACCOUNT: &[Link] = &[
    ("Mes commandes", "/commandes"),
    ("Suivi de livraison", "/commandes"),
    ("Mes coupons", "/coupons"),
    ("Profil et confidentialité", "/compte"),
];
const HELP: &[Link] = &[
    ("Livraison et délais", "/aide/livraison"),
    ("Paiement à la livraison", "/aide/paiement"),
    ("Nous contacter", "/aide/contact"),
];

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="footer">
            <div class="container footer-columns">
                <div class="footer-about">
                    <Logo />
                    <p>
                        "L'épicerie, la maison et la high-tech, livrées partout en Tunisie. Des suggestions pensées pour vous, des prix en dinars."
                    </p>
                </div>
                <FooterColumn title="Boutique" links=SHOP />
                <FooterColumn title="Mon compte" links=ACCOUNT />
                <FooterColumn title="Aide" links=HELP />
            </div>
            <div class="container footer-legal">
                <span>"© 2026 Stockio SmartWarehouse · Tunis, Tunisie"</span>
                <span>"Prix en dinars tunisiens (TND)"</span>
            </div>
        </footer>
    }
}

#[component]
fn FooterColumn(title: &'static str, links: &'static [Link]) -> impl IntoView {
    view! {
        <nav aria-label=title>
            <h2>{title}</h2>
            <ul>
                {links
                    .iter()
                    .map(|(text, href)| view! { <li><a href=*href>{*text}</a></li> })
                    .collect_view()}
            </ul>
        </nav>
    }
}
