//! What is said when a signup fails.

use crate::api::user::register::RegisterError;

pub fn of(error: &RegisterError) -> &'static str {
    match error {
        RegisterError::EmailTaken => "Un compte existe déjà avec cet e-mail.",
        RegisterError::Invalid => {
            "Vérifiez le nom, l'e-mail et le mot de passe (8 caractères minimum)."
        }
        RegisterError::Unavailable => "Inscription impossible pour le moment. Réessayez plus tard.",
    }
}
