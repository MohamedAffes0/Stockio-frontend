//! The usual questions about an order, answered according to its state.

use crate::{data::models::Delivery, format};

/// A question and its answer.
pub type Answer = (&'static str, String);

fn text(question: &'static str, answer: &str) -> Answer {
    (question, answer.to_owned())
}

/// When the parcel is expected; a date that has passed is not announced.
fn expected(delivery: Option<&Delivery>, now: &str) -> String {
    let promised = delivery.and_then(|delivery| delivery.promised_at.as_deref());
    let Some(promised) = promised else {
        return "Votre colis est en route.".to_owned();
    };
    // Both are UTC, written alike.
    match format::deadline(promised, now).filter(|_| promised.get(..19) >= now.get(..19)) {
        Some(deadline) => format!("La livraison est prévue {deadline}."),
        None => {
            "La date prévue est passée : appelez le transporteur ou le service client.".to_owned()
        }
    }
}

/// `status` is `None` without a particular order.
pub fn answers(status: Option<&str>, delivery: Option<&Delivery>, now: &str) -> Vec<Answer> {
    match status {
        Some("pending" | "confirmed") => vec![
            text(
                "Je veux annuler ma commande",
                "Ouvrez la commande et choisissez « Annuler la commande », possible jusqu'à son expédition. Le coupon utilisé vous est rendu.",
            ),
            text(
                "L'adresse ou le téléphone est faux",
                "Une commande ne se modifie pas : annulez-la, puis passez-la à nouveau.",
            ),
            text(
                "Quand serai-je livré ?",
                "La date est fixée quand la commande est confiée à un transporteur. Elle s'affiche sur la page de la commande.",
            ),
        ],
        Some("shipped") => vec![
            ("Où est mon colis ?", expected(delivery, now)),
            text(
                "Je ne serai pas là",
                "Appelez le transporteur pour convenir d'un moment. Son numéro est sur la page de la commande.",
            ),
            text(
                "Je veux annuler ma commande",
                "Une commande expédiée ne peut plus être annulée. Contactez le service client.",
            ),
        ],
        Some("delivered") => vec![
            text(
                "Un article manque ou est abîmé",
                "Contactez le service client avec le numéro de la commande et le nom de l'article.",
            ),
            text(
                "Je n'ai pas reçu le colis",
                "Vérifiez auprès de vos proches et voisins, puis contactez le service client.",
            ),
            text(
                "Je veux donner mon avis",
                "Ouvrez la commande : vous pouvez y noter la livraison et chaque produit.",
            ),
        ],
        Some("cancelled") => vec![
            text(
                "Mon coupon est-il perdu ?",
                "Non : le coupon d'une commande annulée vous est rendu, tant qu'il est encore valable.",
            ),
            text(
                "Je veux la commander à nouveau",
                "Ouvrez la commande : ses articles peuvent être remis au panier.",
            ),
        ],
        Some("returned") => vec![
            text(
                "Pourquoi ma commande est-elle retournée ?",
                "Le transporteur n'a pas pu la remettre. Contactez le service client pour en savoir plus.",
            ),
            text(
                "Je veux la commander à nouveau",
                "Ouvrez la commande : ses articles peuvent être remis au panier.",
            ),
        ],
        _ => vec![
            text(
                "Comment suivre une commande ?",
                "La page « Mes commandes » montre l'état de chacune et sa date de livraison.",
            ),
            text(
                "Comment annuler une commande ?",
                "Depuis la commande, tant qu'elle n'est pas expédiée. Le coupon utilisé vous est rendu.",
            ),
            text(
                "Comment payer ?",
                "Aucun paiement n'est encaissé en ligne : le moyen choisi est réglé avec la livraison.",
            ),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn delivery(promised: Option<&str>) -> Delivery {
        Delivery {
            id: 1,
            order_id: 1,
            status: "in_transit".into(),
            promised_at: promised.map(str::to_owned),
            carrier_company: None,
            carrier_phone: None,
            shipped_at: None,
            delivered_at: None,
            distance_km: None,
            client_rating: None,
        }
    }

    #[test]
    fn tells_where_the_parcel_is() {
        let now = "2026-11-30T08:00:00Z";
        let said = |promised| {
            answers(Some("shipped"), Some(&delivery(promised)), now)[0]
                .1
                .clone()
        };
        assert_eq!(
            said(Some("2026-12-03T17:00:00Z")),
            "La livraison est prévue le 3 décembre avant 18:00."
        );
        assert!(said(Some("2026-11-29T17:00:00Z")).starts_with("La date prévue est passée"));
        assert_eq!(said(None), "Votre colis est en route.");
    }

    #[test]
    fn offers_to_cancel_only_before_the_shipping() {
        let first = |status| answers(status, None, "2026-11-30T08:00:00Z")[0].0;
        assert_eq!(first(Some("confirmed")), "Je veux annuler ma commande");
        assert_eq!(first(Some("delivered")), "Un article manque ou est abîmé");
        assert_eq!(first(None), "Comment suivre une commande ?");
    }
}
