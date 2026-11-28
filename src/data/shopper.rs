//! Cart and place of delivery of a connected client.

use leptos::{prelude::*, task::spawn_local};

use super::{cart::Cart, profile::ClientProfile, session::Session};
use crate::api;

/// Provided by `App`.
#[derive(Clone, Copy)]
pub struct Shopper {
    /// `None` for other accounts, visitors, and while loading.
    pub cart: RwSignal<Option<Cart>>,
    /// Same as `cart`.
    pub profile: Signal<Option<ClientProfile>>,
    cart_version: RwSignal<u32>,
    profile_version: RwSignal<u32>,
}

impl Shopper {
    /// Read again on login and logout, and after a change.
    pub fn load(session: Session) -> Self {
        let is_client =
            Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "client"));
        let cart = RwSignal::new(None);
        let cart_version = RwSignal::new(0);
        // So that a late answer does not undo a newer one.
        let cart_generation = StoredValue::new(0_u32);
        Effect::new(move |_| {
            cart_version.track();
            cart_generation.update_value(|generation| *generation += 1);
            let asked = cart_generation.get_value();
            // Nothing of the previous account is shown after a logout.
            if !is_client.get() {
                cart.set(None);
                return;
            }
            spawn_local(async move {
                let result = api::cart::get().await;
                if cart_generation.get_value() != asked {
                    return;
                }
                if let Ok(read) = result {
                    cart.set(Some(read));
                }
            });
        });

        let profile_version = RwSignal::new(0);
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
            cart,
            profile: Signal::derive(move || profile.get().flatten().filter(|_| is_client.get())),
            cart_version,
            profile_version,
        }
    }

    /// Reads the cart again.
    pub fn cart_changed(self) {
        self.cart_version.try_update(|version| *version += 1);
    }

    pub fn profile_changed(self) {
        self.profile_version.try_update(|version| *version += 1);
    }
}
