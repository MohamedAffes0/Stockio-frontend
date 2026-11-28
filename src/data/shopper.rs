//! What the header shows of a connected client: cart and place of delivery.

use leptos::prelude::*;

use super::{profile::ClientProfile, session::Session};
use crate::api::{self, cart::Summary};

/// Provided by `App`.
#[derive(Clone, Copy)]
pub struct Shopper {
    /// `None` for other accounts, visitors, and while loading.
    pub cart: Signal<Option<Summary>>,
    /// Same.
    pub profile: Signal<Option<ClientProfile>>,
    cart_version: RwSignal<u32>,
    profile_version: RwSignal<u32>,
}

impl Shopper {
    /// Read again on login and logout, and after a change.
    pub fn load(session: Session) -> Self {
        let is_client =
            Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "client"));
        let cart_version = RwSignal::new(0);
        let profile_version = RwSignal::new(0);
        let cart = LocalResource::new(move || {
            cart_version.track();
            let wanted = is_client.get();
            async move {
                match wanted {
                    true => api::cart::summary().await.ok(),
                    false => None,
                }
            }
        });
        let profile = LocalResource::new(move || {
            profile_version.track();
            let wanted = is_client.get();
            async move {
                match wanted {
                    true => api::profile::client_profile().await.ok(),
                    false => None,
                }
            }
        });
        Self {
            // Nothing of the previous account is shown after a logout.
            cart: Signal::derive(move || cart.get().flatten().filter(|_| is_client.get())),
            profile: Signal::derive(move || profile.get().flatten().filter(|_| is_client.get())),
            cart_version,
            profile_version,
        }
    }

    pub fn cart_changed(self) {
        self.cart_version.try_update(|version| *version += 1);
    }

    pub fn profile_changed(self) {
        self.profile_version.try_update(|version| *version += 1);
    }
}
