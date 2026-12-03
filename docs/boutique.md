# Boutique (visiteurs et clients)

[← README du frontend](../README.md)

La page d'accueil lit les routes publiques du backend ; les pages `/connexion` et `/inscription` ouvrent une session. Un client
connecté y voit en plus des suggestions personnelles, sa livraison en cours et son coupon, s'il en a.

La page `/compte` (réservée aux comptes connectés) modifie le nom, l'e-mail, le téléphone et le
mot de passe. Un client y complète aussi son profil, facultatif, et son accord pour les
suggestions. Un visiteur est renvoyé à la connexion.

La page `/catalogue` liste les produits en vente, douze par douze, avec les catégories et leur
nombre de produits ; `?categorie=` la limite à une catégorie et `?q=` (champ de recherche) à un
texte. Le « + » d'une carte ajoute une unité au panier d'un client.

Sur grand écran, l'en-tête montre à un client le lieu de livraison de son profil et son panier
(nombre d'articles et montant).

La page `/promotions` liste les produits qui ont une promotion en cours, la plus forte remise en
premier, avec son dernier jour.

La page `/produits/{id}` montre les photos, le prix, le stock, la description, les frais de
livraison, les caractéristiques, des suggestions et la répartition des notes. Un client y ajoute
le produit à son panier et note ce qu'il a reçu.

La page `/panier` (clients) change les quantités ou retire des produits, montre ce qui manque pour
la livraison offerte, vérifie un code coupon et calcule le total comme le backend. « Complétez
votre panier » vient de `GET /cart/recommendations`, par lequel le backend interroge
`/recommendations/cart` du service ML.

La page `/commande` demande le lieu, le téléphone et le moyen de paiement, puis passe la commande.
`/commande/{id}` la confirme, montre ses étapes et permet de l'annuler avant son expédition.
Aucun paiement n'est encaissé en ligne.

La page `/commandes` (clients) liste les commandes, filtrées par état, avec les photos des
produits et la date de livraison prévue. Elle permet d'annuler avant l'expédition et de suivre une
commande en route.

La page `/commandes/{id}` suit une commande (transporteur, étapes, articles). Une fois livrée, on y
note la livraison et chaque produit, et on peut remettre les mêmes articles au panier.

La page `/coupons` (clients) liste les coupons utilisables, les personnels en premier, avec leur
dernier jour. Si le panier atteint le minimum, « Utiliser maintenant » ouvre le panier avec le
code appliqué ; sinon une barre montre ce qu'il manque.

La page `/aide/contact` répond aux questions courantes et donne le moyen de joindre le service
client. Ouverte depuis une commande (`?commande={id}`), ses réponses suivent l'état de celle-ci et
le transporteur peut être appelé tant que le colis est en route. Aucun message n'est envoyé par
l'application. Le numéro et l'adresse du service client (`src/data/shop/support.rs`) sont fictifs.
