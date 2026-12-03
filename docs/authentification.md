# Authentification et accès

[← README du frontend](../README.md)

## Session

- La connexion (`POST /auth/login`) et l'inscription (`POST /auth/register`) renvoient un **jeton d'accès** et un **jeton de renouvellement**.
- Les deux sont gardés dans le `localStorage` du navigateur sous la clé `stockio.tokens` (`src/api/tokens.rs`) : la session survit à un rechargement. Compromis connu : un script injecté dans la page pourrait les lire.
- Au démarrage, `Session::restore()` appelle `GET /auth/me` avec les jetons stockés. Tant que cette lecture n'est pas finie (`restoring`), la garde d'accès ne redirige personne.
- La déconnexion efface les jetons : ils sont sans état côté backend, l'oubli suffit.

## Renouvellement automatique

Toute requête d'un utilisateur connecté passe par `src/api/authorized.rs` :

1. la requête part avec `Authorization: Bearer <jeton d'accès>` ;
2. si le backend répond `401`, le frontend appelle `POST /auth/refresh` avec le jeton de renouvellement ;
3. si le renouvellement réussit, les nouveaux jetons sont stockés et la requête est rejouée une fois ;
4. si le renouvellement est refusé (`401`), les jetons sont effacés et la session est terminée.

Les jetons ne sont oubliés que lorsque le backend les refuse, jamais parce qu'il est injoignable.

## Rôles et espaces

| Rôle | Espace | Redirections |
|---|---|---|
| visiteur | boutique en lecture | `/admin/*` et `/livreur/*` renvoient vers `/connexion` |
| `client` | boutique complète | `/admin/*` et `/livreur/*` renvoient vers `/` |
| `admin` | administration | tout sauf `/admin/*`, `/compte` et `/produits/:id` renvoie vers `/admin` |
| `carrier` | espace livreur | tout hors `/livreur/*` renvoie vers `/livreur` |

La garde (`guard` dans `components/layout/access.rs`) s'exécute à chaque changement de compte ou d'adresse, avec `replace` pour ne pas polluer l'historique. Elle ne remplace pas les contrôles du backend : c'est lui qui refuse les routes interdites (voir son `docs/authentification.md`).
