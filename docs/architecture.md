# Architecture et structure

[← README du frontend](../README.md)

Le frontend est une application monopage (**SPA**) écrite en Rust avec [Leptos](https://leptos.dev/) 0.8 en rendu côté client (`csr`). Elle est compilée en WebAssembly par [Trunk](https://trunkrs.dev/) et s'exécute entièrement dans le navigateur : `cargo run` ne fonctionne donc pas.

```mermaid
flowchart LR
    N[Navigateur ou APK<br/>Leptos / WebAssembly] -->|/api, /uploads| X[nginx ou proxy Trunk]
    X -->|HTTP / JSON| B[Backend Rust<br/>Axum :3000]
    B --> D[(PostgreSQL)]
    B -->|HTTP interne| M[Service ML<br/>FastAPI :8000]
```

- Le frontend ne parle qu'au **backend**. Le service ML n'est jamais appelé directement : le backend le contacte (suggestions, prévisions, alertes, ciblage des coupons).
- En développement, le proxy de Trunk relaie `/api` et `/uploads` vers le backend. En production (Docker), nginx fait le même relais. Dans l'APK Android, il n'y a pas de relais : l'adresse du backend est écrite au build (voir [android.md](android.md)).

## Structure du code

```
Stockio-frontend/
├── src/
│   ├── main.rs        démarrage (monte `App` dans la page)
│   ├── app.rs         toutes les routes
│   ├── api/           appels au backend
│   │   ├── client.rs      requêtes publiques, adresse du backend (`BASE`, `asset`)
│   │   ├── authorized.rs  requêtes d'un utilisateur connecté, renouvellement du jeton
│   │   ├── save.rs        écritures (POST, PUT, DELETE) et leurs erreurs
│   │   ├── tokens.rs      jetons gardés dans le navigateur
│   │   ├── user/          connexion, inscription, profil, tournée du livreur
│   │   ├── shop/          catalogue, panier, commandes, coupons, avis
│   │   └── admin/         produits, commandes, alertes, prévisions, statistiques…
│   ├── data/          formes des réponses du backend et états partagés
│   │   ├── session.rs, categories.rs, models.rs   communs
│   │   ├── shop/          panier, profil, commandes du client
│   │   └── admin/         tableau de bord, alertes, formulaires…
│   ├── format/        prix, pourcentages, dates et textes en français
│   ├── components/    éléments réutilisables
│   │   ├── layout/        en-tête, navigation, pied de page, gardes d'accès
│   │   ├── product/       carte produit, prix, note, badge de promotion
│   │   ├── order/         badge d'état, annulation
│   │   └── ui/            boutons, champs, icônes, pagination, messages
│   └── pages/         une page (ou un dossier) par écran
│       ├── shop/ purchase/ auth/ account/     boutique, achat, connexion, compte
│       ├── admin/                              administration
│       └── carrier/                            espace livreur
├── styles/            CSS : tokens, base, un fichier par composant
├── public/            favicon, icônes et photos (`images/`)
├── android/           projet Android généré par Capacitor
├── index.html         point d'entrée de Trunk (liste des feuilles de style)
├── Trunk.toml         proxy de développement
├── Dockerfile         build Trunk puis nginx
└── nginx.conf         relais `/api` et `/uploads`, repli vers `index.html`
```

## Couches et sens des dépendances

```
pages  →  components  →  data  →  api  →  backend
   └──────────────────→  format
```

- **`api/`** envoie les requêtes et décode le JSON. Elle ne connaît pas l'interface.
- **`data/`** décrit ce que renvoie le backend (structures `serde`) et porte les états partagés (session, panier, catégories).
- **`format/`** met en forme pour l'affichage : `37.8` devient `37,800 TND`, les dates UTC deviennent des dates tunisiennes. Les montants restent du texte, ils ne passent jamais par des flottants.
- **`components/`** et **`pages/`** construisent l'interface avec des signaux Leptos.

## États partagés

`App` crée quatre contextes disponibles dans toute l'interface :

| Contexte | Rôle |
|---|---|
| `Session` | utilisateur connecté (`None` pour un visiteur) et `restoring`, vrai tant que la session stockée n'est pas relue |
| `Shopper` | panier et lieu de livraison d'un client ; relus à la connexion, à la déconnexion et après chaque modification |
| `Categories` | catégories, chargées une seule fois |
| `AdminChanges` | signal qui prévient le menu admin que ses compteurs (alertes, commandes) doivent être relus |

Les pages chargent leurs données avec `LocalResource` et affichent un message de chargement, une erreur avec « Réessayer », ou le contenu.

## Gabarit de page

`SiteLayout` entoure toutes les routes. Selon le rôle, il montre l'en-tête de la boutique (annonce, recherche, catégories, navigation du bas sur mobile), le menu de l'administration ou la barre du livreur. Les pages `/connexion` et `/inscription` s'affichent seules, sans menu. Il active aussi la garde d'accès décrite dans [authentification.md](authentification.md).
