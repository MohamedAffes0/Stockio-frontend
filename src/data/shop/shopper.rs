//! Cart and place of delivery of a connected client, for the header and the
//! cart page.

use leptos::{prelude::*, task::spawn_local};

use crate::api;
use crate::data::{
    session::Session,
    shop::{cart::Cart, profile::ClientProfile},
};

/// Provided by `App`.
#[derive(Clone, Copy)]
pub struct Shopper {
    /// `None` for other accounts, visitors, and while loading.
    pub cart: RwSignal<Option<Cart>>,
    /// The cart could not be read.
    pub cart_failed: RwSignal<bool>,
    /// Same as `cart`.
    pub profile: Signal<Option<ClientProfile>>,
    cart_version: RwSignal<u32>,
    profile_version: RwSignal<u32>,
    /// Raised by every change, so that a late answer does not undo a newer one.
    cart_generation: StoredValue<u32>,
}

impl Shopper {
    /// Read again on login and logout, and after a change.
    pub fn load(session: Session) -> Self {
        let is_client =
            Memo::new(move |_| session.user.get().is_some_and(|user| user.role == "client"));
        let cart = RwSignal::new(None);
        let cart_failed = RwSignal::new(false);
        let cart_version = RwSignal::new(0);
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
                let result = api::shop::cart::get().await;
                if cart_generation.get_value() != asked {
                    return;
                }
                cart_failed.set(result.is_err());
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
                    true => api::user::profile::client_profile().await.ok(),
                    false => None,
                }
            }
        });
        Self {
            cart,
            cart_failed,
            profile: Signal::derive(move || profile.get().flatten().filter(|_| is_client.get())),
            cart_version,
            profile_version,
            cart_generation,
        }
    }

    /// Reads the cart again.
    pub fn cart_changed(self) {
        self.cart_version.try_update(|version| *version += 1);
    }

    /// Takes the cart that a change returned.
    pub fn set_cart(self, cart: Cart) {
        self.cart_generation
            .update_value(|generation| *generation += 1);
        self.cart_failed.set(false);
        self.cart.set(Some(cart));
    }

    pub fn profile_changed(self) {
        self.profile_version.try_update(|version| *version += 1);
    }
}
