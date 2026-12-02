//! Keeps every account in its own space: the dashboard for an admin, the tour
//! for a carrier, the shop for the others.

use leptos::prelude::*;
use leptos_router::{NavigateOptions, hooks::use_navigate};

use crate::data::session::Session;

/// Where to send who asks for `path`, `None` to let them in. `role` is `None`
/// for a visitor.
fn redirect(role: Option<&str>, path: &str) -> Option<&'static str> {
    let administration = is_administration(path);
    let carrier_space = is_carrier_space(path);
    match role {
        Some("carrier") => (!carrier_space).then_some("/livreur"),
        // An admin does not shop; only their account is shared with the others,
        // and the page of a product, to see it as it is sold.
        Some("admin") => {
            let shared = path == "/compte" || path.starts_with("/produits/");
            (!administration && !shared).then_some("/admin")
        }
        Some(_) => (administration || carrier_space).then_some("/"),
        None => (administration || carrier_space).then_some("/connexion"),
    }
}

pub fn is_administration(path: &str) -> bool {
    path == "/admin" || path.starts_with("/admin/")
}

pub fn is_carrier_space(path: &str) -> bool {
    path == "/livreur" || path.starts_with("/livreur/")
}

/// Redirects once the session is known, on every change of account or address.
pub fn guard(path: Memo<String>) {
    let session = expect_context::<Session>();
    let navigate = use_navigate();
    Effect::new(move |_| {
        let path = path.get();
        let user = session.user.get();
        if session.restoring.get() {
            return;
        }
        let role = user.as_ref().map(|user| user.role.as_str());
        if let Some(target) = redirect(role, &path) {
            let options = NavigateOptions {
                replace: true,
                ..Default::default()
            };
            navigate(target, options);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_an_admin_out_of_the_shop() {
        assert_eq!(redirect(Some("admin"), "/"), Some("/admin"));
        assert_eq!(redirect(Some("admin"), "/panier"), Some("/admin"));
        assert_eq!(redirect(Some("admin"), "/admin"), None);
        assert_eq!(redirect(Some("admin"), "/admin/produits"), None);
        assert_eq!(redirect(Some("admin"), "/compte"), None);
        assert_eq!(redirect(Some("admin"), "/produits/17"), None);
    }

    #[test]
    fn keeps_a_carrier_in_the_tour() {
        assert_eq!(redirect(Some("carrier"), "/"), Some("/livreur"));
        assert_eq!(redirect(Some("carrier"), "/compte"), Some("/livreur"));
        assert_eq!(redirect(Some("carrier"), "/livreur"), None);
        assert_eq!(redirect(Some("carrier"), "/livreur/profil"), None);
        assert_eq!(redirect(Some("client"), "/livreur"), Some("/"));
        assert_eq!(redirect(Some("admin"), "/livreur"), Some("/admin"));
        assert_eq!(redirect(None, "/livreur/historique"), Some("/connexion"));
    }

    #[test]
    fn keeps_the_others_out_of_the_dashboard() {
        assert_eq!(redirect(Some("client"), "/admin"), Some("/"));
        assert_eq!(
            redirect(Some("carrier"), "/admin/alertes"),
            Some("/livreur")
        );
        assert_eq!(redirect(None, "/admin"), Some("/connexion"));
        assert_eq!(redirect(None, "/"), None);
        assert_eq!(redirect(Some("client"), "/administration"), None);
    }
}
