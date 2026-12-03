# Styles

[← README du frontend](../README.md)

Les styles sont en CSS pur, sans framework, dans `styles/`.

```
styles/
├── tokens.css     couleurs, polices, rayons, largeurs
├── base.css       éléments de base
├── layout/        en-tête, logo, recherche, navigation, pied de page
├── ui/            boutons, champs, badges, messages
├── product/       carte produit, prix, note, promotion
├── pages/         un sous-dossier par page à plusieurs fichiers
├── admin/         menu et pages de l'administration
├── carrier/       espace livreur
└── home/          sections de l'accueil
```

## Jetons (`tokens.css`)

| Variable | Valeur | Usage |
|---|---|---|
| `--background` | `#f6f5f0` | fond de page |
| `--surface` | `#ffffff` | cartes, champs |
| `--text` / `--muted` | `#20231c` / `#6b6d63` | texte, texte secondaire |
| `--border` | `#e4e2d9` | bordures |
| `--green`, `--green-dark`, `--green-soft` | `#33402a`, `#222a1c`, `#e4e9d9` | couleur de marque, boutons, fonds doux |
| `--sand` | `#e4dacb` | fonds secondaires |
| `--amber`, `--amber-soft` | `#99600f`, `#fbeed3` | avertissements |
| `--red` | `#b1432d` | erreurs, ruptures |
| `--font-title` | Instrument Serif | titres et logo |
| `--font-text` | Instrument Sans | texte |

Les polices viennent de Google Fonts (`index.html`).

## Règles

- Chaque fichier contient les règles d'un composant et ses *media queries* (**640 px** et **1024 px**). L'interface est pensée mobile d'abord.
- Tout nouveau fichier doit être ajouté dans `index.html` (`<link data-trunk rel="css" ...>`). L'**ordre des liens compte** : `home/` vient en dernier pour ajuster les composants communs.
- Les couleurs et polices passent par les variables de `tokens.css`, pas par des valeurs écrites en dur.
- Les icônes sont des tracés SVG intégrés (`components/ui/icon_paths.rs`), composant `<Icon name="..."/>` ; elles suivent la couleur du texte.

## Logo et icônes de l'application

Le logo (carton d'archive vert, « Stock*io* » en Instrument Serif et la ligne « SMARTWAREHOUSE ») s'affiche dans l'application par `components/layout/logo.rs` (le mot « Stockio » et la ligne, sans le carton) et `styles/layout/logo.css`. Le carton se retrouve dans le favicon (`public/favicon.svg`, `favicon.png`, `apple-touch-icon.png`) et l'icône Android.
