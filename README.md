<p align="center">
    <picture>
        <source media="(prefers-color-scheme: dark)" srcset="./docs/images/logo-dark.svg">
        <source media="(prefers-color-scheme: light)" srcset="./docs/images/logo-light.svg">
        <img src="./docs/images/logo-light.svg" width=450px>
    </picture>
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Frontend-Leptos-EF3939?logo=rust&logoColor=white">
    <img src="https://img.shields.io/badge/Language-Rust-orange?logo=rust&logoColor=white">
    <img src="https://img.shields.io/badge/WebAssembly-654FF0?logo=webassembly&logoColor=white">
    <img src="https://img.shields.io/badge/Build-Trunk-4CAF50">
    <img src="https://img.shields.io/badge/Android-Capacitor-119EFF?logo=capacitor&logoColor=white">
    <img src="https://img.shields.io/badge/Docker-ready-2496ED?logo=docker&logoColor=white">
    <img src="https://img.shields.io/badge/CI-GitHub%20Actions-2088FF?logo=githubactions&logoColor=white">
</p>

# Frontend Stockio

Interface de Stockio (e-commerce et gestion de stock pour la Tunisie), écrite en Rust avec **Leptos** et compilée en **WebAssembly**. Une seule application sert trois espaces selon le compte : la **boutique** (visiteurs et clients), l'**administration** et l'**espace livreur**. Elle s'ouvre dans un navigateur ou, empaquetée avec Capacitor, dans une **application Android (APK)**.

Elle parle uniquement au backend (`Stockio-backend`), qui s'appuie lui-même sur le service ML (`Stockio-ml`) pour les suggestions, les prévisions, les alertes et le ciblage des coupons.

## Technologies

| Domaine | Technologie |
|---|---|
| Langage | [Rust](https://www.rust-lang.org) (édition 2024), compilé en WebAssembly (`wasm32-unknown-unknown`) |
| Interface | [Leptos](https://leptos.dev) 0.8 (rendu côté client, signaux) et `leptos_router` (routes) |
| Build | [Trunk](https://trunkrs.dev) 0.22 (compilation, feuilles de style, serveur de développement et proxy) |
| Appels au backend | [gloo-net](https://github.com/rustwasm/gloo) (HTTP), [serde](https://serde.rs) (JSON), `web-sys` (envoi de fichiers) |
| Session | [gloo-storage](https://github.com/rustwasm/gloo) (jetons dans le `localStorage`) |
| Styles | CSS pur, un fichier par composant, polices Instrument Serif et Instrument Sans |
| Application Android | [Capacitor](https://capacitorjs.com) 7 (WebView), Gradle, Java 21 |
| Serveur web | [nginx](https://nginx.org) (fichiers statiques et relais `/api`, `/uploads`) |
| Conteneurs | Docker et Docker Compose (avec `Stockio-backend` et `Stockio-ml`) |
| Intégration continue | GitHub Actions : format, clippy, tests, build Trunk |

## Structure

```
Stockio-frontend/
├── src/
│   ├── app.rs        routes
│   ├── api/          appels au backend, jetons
│   ├── data/         formes des réponses, états partagés (session, panier)
│   ├── format/       prix, dates et textes en français
│   ├── components/   en-tête, navigation, cartes produit, champs, icônes
│   └── pages/        shop/, purchase/, auth/, account/, admin/, carrier/
├── styles/           tokens, base, un fichier par composant
├── public/           favicon et photos
├── android/          projet Android (Capacitor)
├── docs/             documentation
├── Dockerfile, nginx.conf, Trunk.toml
└── .github/workflows/  intégration continue
```

## Documentation

| Fichier | Contenu |
|---|---|
| [Architecture et structure](docs/architecture.md) | couches, états partagés, gabarit de page |
| [Routes](docs/routes.md) | toutes les adresses, par espace |
| [Authentification et accès](docs/authentification.md) | session, renouvellement des jetons, rôles et redirections |
| [Communication avec le backend](docs/api-backend.md) | adresse du backend, routes utilisées, erreurs |
| [Boutique](docs/boutique.md) | pages des visiteurs et des clients |
| [Administration](docs/administration.md) | tableau de bord, catalogue, commandes, ML |
| [Espace livreur](docs/livreur.md) | tournée, livraison, historique |
| [Styles](docs/styles.md) | jetons, règles, icônes |
| [Lancer et déployer](docs/deploiement.md) | développement, Docker, nginx, variables |
| [Application Android](docs/android.md) | construire et installer l'APK |
| [Tests et CI](docs/tests.md) | commandes et intégration continue |

## Démarrage

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve --open        # http://127.0.0.1:8080
```

Le backend (`../Stockio-backend`, `cargo run`) doit écouter sur `127.0.0.1:3000` ; Trunk relaie `/api` et `/uploads` vers lui. `cargo run` ne fonctionne pas : l'application s'exécute dans le navigateur.

**Avec Docker**, depuis le dossier parent qui contient les trois dépôts :

```bash
docker compose up -d --build        # puis http://localhost:8080
```

**Application Android** : voir [docs/android.md](docs/android.md).

## Vérifier

```bash
cargo fmt --check
cargo clippy --locked --all-targets --target wasm32-unknown-unknown -- -D warnings
cargo test --locked
trunk build --release --locked
```
