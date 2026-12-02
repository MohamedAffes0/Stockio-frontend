//! What is said when a login fails.

use crate::api::user::auth::LoginError;

pub fn of(error: &LoginError) -> String {
    match error {
        LoginError::Refused => "E-mail ou mot de passe incorrect.".to_owned(),
        LoginError::TooManyAttempts(seconds) => {
            let wait = match seconds.div_ceil(60) {
                0 | 1 => "une minute".to_owned(),
                minutes => format!("{minutes} minutes"),
            };
            format!("Trop d'essais de connexion. Réessayez dans {wait}.")
        }
        LoginError::Unavailable => {
            "Connexion impossible pour le moment. Réessayez plus tard.".to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_the_wait_up_to_minutes() {
        let wait = |seconds| of(&LoginError::TooManyAttempts(seconds));
        assert!(wait(45).ends_with("dans une minute."));
        assert!(wait(61).ends_with("dans 2 minutes."));
        assert!(wait(900).ends_with("dans 15 minutes."));
    }
}
