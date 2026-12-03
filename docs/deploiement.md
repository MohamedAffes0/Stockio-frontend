# Lancer et déployer

[← README du frontend](../README.md)

## Développement

Le backend (`../Stockio-backend`, `cargo run`) doit écouter sur `127.0.0.1:3000`. Sans le service ML (port 8000), la section des suggestions est masquée.

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve --open        # http://127.0.0.1:8080
```

Trunk relaie `/api` et `/uploads` vers le backend (`Trunk.toml`), qui n'accepte les autres origines que si `CORS_ORIGINS` est défini. `cargo run` ne fonctionne pas : l'application s'exécute dans le navigateur.

## Docker (tout le projet)

Depuis le dossier parent, qui contient `Stockio-backend`, `Stockio-frontend` et `Stockio-ml` :

```bash
docker compose up -d --build        # puis http://localhost:8080
```

Le `Dockerfile` du frontend a deux étapes :

1. **builder** (`rust:1.97-slim-bookworm`) : ajoute la cible `wasm32-unknown-unknown`, télécharge Trunk (`TRUNK_VERSION`) et lance `trunk build --release` ;
2. **exécution** (`nginx:1-alpine`) : copie `dist/` et `nginx.conf`.

`nginx.conf` reproduit le proxy de Trunk :

| Chemin | Destination |
|---|---|
| `/api/` | `http://backend:3000/` (envois jusqu'à 20 Mo) |
| `/uploads/` | `http://backend:3000/uploads/` |
| tout le reste | le fichier, sinon `index.html` (application monopage) |

Le port publié est `FRONTEND_PORT` (8080 par défaut, sur `127.0.0.1` seulement).

## Build de production sans Docker

```bash
trunk build --release        # sortie dans dist/
```

Le serveur web doit faire le même relais que `nginx.conf`, ou le build doit être fait avec `API_BASE=https://api.exemple.tn` pour appeler le backend directement (il faut alors `CORS_ORIGINS` côté backend).

## Variables

| Variable | Où | Rôle |
|---|---|---|
| `API_BASE` | build (Trunk, APK) | adresse absolue du backend, sans slash final ; par défaut `/api` |
| `FRONTEND_PORT` | Docker Compose | port publié du site (8080) |
| `FRONTEND_PATH` | Docker Compose | dossier du frontend (`./Stockio-frontend`) |
