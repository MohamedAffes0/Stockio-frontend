# Administration

[← README du frontend](../README.md)

Un compte admin n'a pas la boutique : il arrive sur `/admin`, avec son menu à gauche, ouvert par un
bouton sur petit écran. Les compteurs du menu (alertes, commandes) viennent de `GET /stats/overview`. Seuls `/compte` et la page d'un produit sont communs ; les autres comptes
sont renvoyés hors de `/admin`.

Menu : tableau de bord, alertes, prévisions, ciblage des coupons, produits, commandes, coupons, livreurs, utilisateurs (voir aussi les promotions, catégories et livraisons ci-dessous). Les routes sont listées dans [routes.md](routes.md).

## Pilotage

Le tableau de bord montre, pour 7 jours, 30 jours, le mois en cours ou des dates choisies, le
chiffre d'affaires, les commandes, le panier moyen et les nouveaux clients, comparés à la période
précédente (aux mêmes jours du mois précédent pour un mois), les ventes par jour (par mois au-delà
de 62 jours), les statuts et les meilleures ventes. S'y ajoutent ce qui reste à traiter, une alerte
ouverte de chaque type et l'état des prévisions, qu'on peut recalculer. La période choisie est gardée
dans le navigateur (`localStorage`) et retrouvée en revenant sur la page.

`/admin/alertes` liste les alertes du service ML (rupture, surstock, retard de livraison), filtrables
par type, gravité et état. Le détail d'une alerte (colonne sur grand écran, panneau sinon) montre
l'état actuel du produit ou de la livraison, la quantité à commander pour une rupture, ajoutable au
stock après confirmation, et permet de la résoudre. Les alertes de stock se recalculent depuis la
page.

`/admin/previsions` montre la demande prévue par le service ML sur 28 jours : la courbe du produit
choisi, avec le jour où son stock sera épuisé, et la liste des produits (filtrable par catégorie,
triable par couverture ou demande). On peut y relancer les prévisions, la page suit alors le calcul.
`?produit=12` ouvre la courbe d'un produit.

`/admin/ciblage` classe les clients selon le gain qu'un coupon apporte à leur probabilité d'achat
(service ML), pour la remise et le minimum choisis. Les clients qui ont déjà un coupon ouvert sont
écartés, on peut en décocher, puis créer un coupon personnel par client choisi.

## Catalogue

`/admin/produits` liste le catalogue, 9 produits par page : recherche (nom, marque, référence),
catégorie et état (en rupture, stock bas, en promotion, inactifs), gardé dans l'adresse
(`?filtre=rupture`). La couverture prévue compte les jours que dure le stock au rythme de la demande
prévue ; l'étincelle signale un stock épuisé avant le délai du fournisseur.

`/admin/produits/nouveau` et `/admin/produits/{id}` sont le même formulaire : informations, prix et
marge, stock (ajusté à part, pour ne pas écraser les commandes en cours), options et, une fois le
produit créé, images (envoyées dès leur choix). La référence ne se modifie plus ensuite. À côté,
l'alerte ouverte, la demande prévue, la promotion en cours et la note moyenne. « Voir dans la
boutique » ouvre la page du produit, la seule de la boutique qu'un administrateur voit.

`/admin/categories` liste les catégories et le nombre de produits de chacune ; `/admin/categories/nouveau` et `/admin/categories/:id` donnent le nom et l'icône (SVG).

`/admin/promotions` liste les promotions par période et permet de les supprimer ; `/admin/promotions/nouveau` et `/admin/promotions/:id` fixent le produit, la remise et les jours.

`/admin/coupons` liste les coupons par type et par période et permet de les supprimer ; `/admin/coupons/nouveau` et `/admin/coupons/:id` fixent le code, la remise et les dates.

## Commandes et livraisons

`/admin/commandes` liste les commandes de la boutique, les plus récentes d'abord.

`/admin/commandes/{id}`, ouverte depuis la liste, montre les articles, le détail du total, les
étapes, le client, la livraison et le paiement. On y confirme une commande en attente et on annule
une commande pas encore expédiée ; une commande confirmée mène à son affectation. La date de
confirmation n'est pas connue, le backend ne la garde pas.

`/admin/livraisons` suit les livraisons par onglet (`?onglet=` : en cours, à affecter, livrées
aujourd'hui, échecs), avec l'alerte de retard du service ML. Le panneau donne une commande confirmée
(`?commande={id}`, sinon la première en attente) à un livreur, ceux de la zone d'abord, avec la date
promise (heure de Tunis) et la distance.

`/admin/livreurs` montre les livreurs et leur charge, filtrés par véhicule (`?vehicule=`) ; `/admin/livreurs/nouveau` ajoute un livreur avec son compte.

## Comptes

`/admin/utilisateurs` liste et filtre les comptes ; `/admin/utilisateurs/nouveau` et `/admin/utilisateurs/:id` ajoutent ou modifient un compte (activation, mot de passe).
