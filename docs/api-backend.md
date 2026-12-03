# Communication avec le backend

[← README du frontend](../README.md)

## Adresse du backend

`src/api/client.rs` définit :

- `BASE` : préfixe de tous les appels. Par défaut `/api`, relayé par Trunk ou nginx. Si `API_BASE` est défini au build (`API_BASE=https://api.exemple.tn`, sans slash final), `BASE` devient cette adresse : c'est le cas de l'APK.
- `asset(chemin)` : adresse d'un fichier du backend. Un chemin `/uploads/...` reçoit le préfixe `API_BASE` quand il existe ; les autres chemins (photos de `public/images/`) restent inchangés. Toutes les images venant du backend (produits, catégories) passent par `asset`.

## Modules

| Fichier | Rôle |
|---|---|
| `client.rs` | `GET` publics (`get`, `get_optional`), `ApiError` |
| `authorized.rs` | requêtes connectées avec renouvellement du jeton (voir [authentification.md](authentification.md)) |
| `save.rs` | `POST`, `PUT`, `DELETE` ; `SaveError` : `SignedOut`, `Refused(statut)`, `Unavailable` |
| `tokens.rs` | lecture, écriture et effacement des jetons |

## Routes du backend utilisées

| Dossier | Routes appelées |
|---|---|
| `api/user/` | `/auth/login`, `/auth/register`, `/auth/refresh`, `/auth/me`, `/clients/me`, `/deliveries` (tournée et historique du livreur) |
| `api/shop/` | `/categories`, `/products`, `/products/:id/reviews`, `/promotions`, `/recommendations`, `/cart`, `/cart/items/:id`, `/cart/recommendations`, `/shipping`, `/orders`, `/orders/:id/cancel`, `/coupons`, `/deliveries/:id/rating` |
| `api/admin/` | `/stats/overview`, `/stats/sales`, `/stats/top-products`, `/alerts`, `/alerts/:id/resolve`, `/alerts/refresh`, `/forecasts`, `/forecasts/refresh`, `/forecasts/status`, `/products` (fiche, stock, images, prévision), `/orders/:id/status`, `/orders/counts`, `/deliveries`, `/deliveries/counts`, `/carriers`, `/promotions`, `/coupons`, `/coupons/campaigns`, `/categories`, `/users`, `/users/:id/active`, `/users/:id/password` |

Le détail des routes, des champs et des codes de réponse est dans la documentation du backend (`Stockio-backend/docs/api.md`).

## Gestion des erreurs

- Une lecture qui échoue donne une `ApiError` (message pour la console) ; la page affiche « Impossible de charger… » avec un bouton pour réessayer.
- Une écriture donne une `SaveError` : la page distingue une session terminée, un refus du backend (message du formulaire) et un backend injoignable.
- Les montants et pourcentages restent du texte entre le backend et l'écran (voir `format/money.rs`).

## Images et fichiers

Les images sont envoyées en `multipart/form-data` (`post_form`, `put_form`) : le navigateur écrit lui-même l'en-tête `Content-Type` avec sa séparation. Le backend les compresse en WebP et limite la taille ; nginx accepte jusqu'à 20 Mo (`client_max_body_size`).
