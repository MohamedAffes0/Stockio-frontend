//! Who is connected, for every part of the page.

use leptos::{prelude::*, task::spawn_local};

use super::models::User;
use crate::api;

/// Provided by `App`.
#[derive(Clone, Copy)]
pub struct Session {
    /// `None` for a visitor.
    pub user: RwSignal<Option<User>>,
}

impl Session {
    /// Starts as a visitor, then reopens the stored session if there is one.
    pub fn restore() -> Self {
        let session = Self {
            user: RwSignal::new(None),
        };
        spawn_local(async move {
            if let Some(user) = api::auth::current_user().await {
                session.user.set(Some(user));
            }
        });
        session
    }

    /// Tokens are stateless: forgetting them is enough.
    pub fn close(self) {
        api::tokens::clear();
        self.user.set(None);
    }
}
