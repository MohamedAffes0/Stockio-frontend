# Espace livreur

[← README du frontend](../README.md)

Un compte `carrier` n'a ni la boutique ni l'administration : il arrive sur `/livreur` et y reste (voir [authentification.md](authentification.md)). Sa navigation propose Tournée, Historique et Profil.

| Route | Rôle |
|---|---|
| `/livreur` | tournée du jour, en deux onglets : **À faire** et **Terminées**, avec les totaux du jour |
| `/livreur/livraison/:id` | une livraison : adresse, client (numéro cliquable, `tel:`), colis, et le bouton qui démarre puis termine la livraison |
| `/livreur/historique` | livraisons terminées, par jour, avec leur détail |
| `/livreur/profil` | même page que `/compte` : nom, e-mail, téléphone, mot de passe |

Quand une livraison échoue ou prend du retard, une fiche demande le **motif** (client absent, adresse incorrecte, trafic, etc.). Le motif est envoyé au backend avec le changement d'état (`PUT /deliveries/:id/status`).

Les données viennent de `GET /deliveries?state=in_progress` et `?state=finished` (`src/api/user/tour.rs` et `history.rs`).
