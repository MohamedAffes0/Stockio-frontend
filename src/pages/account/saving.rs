//! The state shared by the forms of the account while they save.

use leptos::{prelude::*, task::spawn_local};

use crate::{api::profile::SaveError, components::ui::form_notice::Notice, data::session::Session};

#[derive(Clone, Copy)]
pub struct Saving {
    pub sending: RwSignal<bool>,
    pub notice: RwSignal<Notice>,
    session: Session,
}

impl Saving {
    pub fn new() -> Self {
        Self {
            sending: RwSignal::new(false),
            notice: RwSignal::new(None),
            session: expect_context::<Session>(),
        }
    }

    /// Runs `task` unless one is already running. `refused` words the statuses
    /// that the user can do something about.
    pub fn run(
        self,
        task: impl Future<Output = Result<(), SaveError>> + 'static,
        done: &'static str,
        refused: fn(u16) -> Option<&'static str>,
    ) {
        if self.sending.get_untracked() {
            return;
        }
        self.sending.set(true);
        self.notice.set(None);
        spawn_local(async move {
            let result = task.await;
            // The user may have left the page meanwhile.
            self.sending.try_set(false);
            let failed = "Enregistrement impossible pour le moment. Réessayez plus tard.";
            let notice = match result {
                Ok(()) => Ok(done),
                // The page then leaves for the login.
                Err(SaveError::SignedOut) => return self.session.close(),
                Err(SaveError::Refused(status)) => Err(refused(status).unwrap_or(failed)),
                Err(SaveError::Unavailable) => Err(failed),
            };
            self.notice.try_set(Some(notice));
        });
    }
}
