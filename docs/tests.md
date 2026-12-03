# Tests et intégration continue

[← README du frontend](../README.md)

## Commandes

```bash
cargo fmt --check
cargo clippy --locked --all-targets --target wasm32-unknown-unknown -- -D warnings
cargo test --locked
trunk build --release --locked
```

Ce sont les quatre étapes de la CI. `clippy` se lance pour la cible `wasm32-unknown-unknown`, car l'application ne s'exécute que dans le navigateur.

## Tests

`cargo test` lance des tests unitaires natifs (97 tests dans 38 modules). Ils portent sur la logique qui ne dépend pas du navigateur :

- la garde d'accès par rôle (`components/layout/access.rs`) ;
- le formatage des montants, pourcentages, dates et nombres (`format/`) ;
- les calculs et filtres des données (`data/`) : panier, périodes du tableau de bord, filtres d'alertes, formulaires.

Les pages, qui dépendent de Leptos et du DOM, ne sont pas testées automatiquement.

## Intégration continue

`.github/workflows/ci.yml` s'exécute à chaque push et pull request : Rust 1.97.1 (même version que le backend), cible WebAssembly, installation de Trunk à une version et une somme SHA-256 fixées, puis les quatre étapes ci-dessus. Un nouveau push sur la même branche remplace l'exécution en cours.
