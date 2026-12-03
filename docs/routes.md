# Routes de l'application

[← README du frontend](../README.md)

Toutes les routes sont déclarées dans `src/app.rs`. Une adresse inconnue affiche « Page introuvable ». L'accès par rôle est imposé par la garde de `src/components/layout/access.rs` (voir [authentification.md](authentification.md)).

## Boutique (visiteurs et clients)

| Route | Page | Accès |
|---|---|---|
| `/` | accueil | tous |
| `/catalogue` | catalogue (`?categorie=`, `?q=`) | tous |
| `/promotions` | produits en promotion | tous |
| `/produits/:id` | fiche produit | tous, y compris l'admin |
| `/aide/contact` | aide et contact (`?commande=`) | tous |
| `/connexion`, `/inscription` | session | visiteurs |
| `/panier` | panier | clients |
| `/commande` | validation de la commande | clients |
| `/commande/:id` | confirmation | clients |
| `/commandes` | mes commandes | clients |
| `/commandes/:id` | suivi d'une commande | clients |
| `/coupons` | mes coupons | clients |
| `/compte` | mon compte | tous les comptes connectés |

## Administration (`admin`)

| Route | Page |
|---|---|
| `/admin` | tableau de bord |
| `/admin/alertes` | alertes du service ML |
| `/admin/previsions` | prévisions de demande (`?produit=`) |
| `/admin/ciblage` | ciblage des coupons |
| `/admin/livraisons` | livraisons (`?onglet=`, `?commande=`) |
| `/admin/produits`, `/admin/produits/nouveau`, `/admin/produits/:id` | catalogue et fiche produit |
| `/admin/commandes`, `/admin/commandes/:id` | commandes |
| `/admin/promotions`, `/nouveau`, `/:id` | promotions |
| `/admin/coupons`, `/nouveau`, `/:id` | coupons |
| `/admin/categories`, `/nouveau`, `/:id` | catégories |
| `/admin/utilisateurs`, `/nouveau`, `/:id` | comptes |
| `/admin/livreurs`, `/admin/livreurs/nouveau` | livreurs |

## Espace livreur (`carrier`)

| Route | Page |
|---|---|
| `/livreur` | tournée du jour |
| `/livreur/livraison/:id` | une livraison |
| `/livreur/historique` | livraisons terminées |
| `/livreur/profil` | profil (même page que `/compte`) |

Les détails de chaque espace sont dans [boutique.md](boutique.md), [administration.md](administration.md) et [livreur.md](livreur.md).
