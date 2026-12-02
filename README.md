# Stockio — frontend

Interface web de Stockio, écrite en Rust avec [Leptos](https://leptos.dev/) 0.8 (rendu côté
client) et servie par [Trunk](https://trunkrs.dev/). La page d'accueil lit les routes
publiques du backend ; les pages `/connexion` et `/inscription` ouvrent une session. Un client
connecté y voit en plus des suggestions personnelles, sa livraison en cours et son coupon, s'il en a.

La page `/compte` (réservée aux comptes connectés) modifie le nom, l'e-mail, le téléphone et le
mot de passe. Un client y complète aussi son profil, facultatif, et son accord pour les
suggestions. Un visiteur est renvoyé à la connexion.

La page `/catalogue` liste les produits en vente, douze par douze, avec les catégories et leur
nombre de produits ; `?categorie=` la limite à une catégorie et `?q=` (champ de recherche) à un
texte. Le « + » d'une carte ajoute une unité au panier d'un client.

Sur grand écran, l'en-tête montre à un client le lieu de livraison de son profil et son panier
(nombre d'articles et montant).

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

Un compte admin n'a pas la boutique : il arrive sur `/admin`, avec son menu à gauche, ouvert par un
bouton sur petit écran. Les compteurs du menu viennent de `GET /stats/overview`. Les autres entrées
du menu sont à construire. Seuls `/compte` et la page d'un produit sont communs ; les autres comptes
sont renvoyés hors de `/admin`.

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

`/admin/produits` liste le catalogue, 9 produits par page : recherche (nom, marque, référence),
catégorie et état (en rupture, stock bas, en promotion, inactifs), gardé dans l'adresse
(`?filtre=rupture`). La couverture prévue compte les jours que dure le stock au rythme de la demande
prévue ; l'étincelle signale un stock épuisé avant le délai du fournisseur.

`/admin/produits/nouveau` et `/admin/produits/{id}` sont le même formulaire : informations, prix et
marge, stock (ajusté à part, pour ne pas écraser les commandes en cours), options et, une fois le
produit créé, images (envoyées dès leur choix). La référence ne se modifie plus ensuite. À côté,
l'alerte ouverte, la demande prévue, la promotion en cours et la note moyenne. « Voir dans la
boutique » ouvre la page du produit, la seule de la boutique qu'un administrateur voit.

`/admin/commandes/{id}`, ouverte depuis la liste, montre les articles, le détail du total, les
étapes, le client, la livraison et le paiement. On y confirme une commande en attente et on annule
une commande pas encore expédiée ; une commande confirmée mène à son affectation. La date de
confirmation n'est pas connue, le backend ne la garde pas.

`/admin/livraisons` suit les livraisons par onglet (`?onglet=` : en cours, à affecter, livrées
aujourd'hui, échecs), avec l'alerte de retard du service ML. Le panneau donne une commande confirmée
(`?commande={id}`, sinon la première en attente) à un livreur, ceux de la zone d'abord, avec la date
promise (heure de Tunis) et la distance.

La page `/promotions` liste les produits qui ont une promotion en cours, la plus forte remise en
premier, avec son dernier jour.

La page `/produits/{id}` montre les photos, le prix, le stock, la description, les frais de
livraison, les caractéristiques, des suggestions et la répartition des notes. Un client y ajoute
le produit à son panier et note ce qu'il a reçu.

Les jetons sont gardés dans le `localStorage` du navigateur : la session survit à un rechargement,
mais un script injecté dans la page pourrait les lire.

## Lancer

Le backend (`../Stockio-backend`, `cargo run`) doit écouter sur `127.0.0.1:3000`. Sans le
service ML (port 8000), la section des suggestions est masquée.

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve --open        # http://127.0.0.1:8080
```

Trunk relaie `/api` et `/uploads` vers le backend (`Trunk.toml`), qui n'a pas de CORS. En
production, le serveur web doit faire le même relais.

`cargo run` ne fonctionne pas : l'application s'exécute dans le navigateur.

## Structure

```
src/
  app.rs          routes
  api/            appels au backend : user/ (connexion, profil), shop/ (boutique et achats),
                  admin/ ; à la racine, le transport (requêtes, jetons)
  format/         prix, pourcentages, dates et textes en français
  data/           formes des réponses du backend : shop/, admin/ ; à la racine, ce qui est commun
                  (session, catégories, jours)
  components/     réutilisables : layout/ (en-tête, navigation, pied de page), product/, ui/
  pages/          une page par module ; home/ a un fichier par section
styles/           tokens.css (couleurs, polices), base.css, puis un fichier par composant dans
                  layout/, admin/, ui/, product/, pages/ (un sous-dossier par page à plusieurs
                  fichiers) et home/
public/images/    photos
```

## Styles

Chaque fichier contient les règles d'un composant et ses media queries (640 px et 1024 px). Un
nouveau fichier doit être ajouté dans `index.html` ; l'ordre des liens compte, `home/` venant en
dernier pour ajuster les composants communs.

## Réglages utiles

- Photo d'accueil : `public/images/hero.webp` (`PHOTO` dans `src/pages/shop/home/hero.rs`), image
  fournie par l'équipe.
- Photo de la connexion : `public/images/login.webp`, image fournie par l'équipe ; celle de
  l'inscription, `public/images/register.webp`, aussi. Les images des produits et les icônes viennent du backend.

## Vérifier

```bash
cargo fmt --check
cargo clippy --all-targets --target wasm32-unknown-unknown -- -D warnings
cargo test
trunk build --release
```

## Application Android (APK)

L'APK embarque le build du frontend dans une WebView avec [Capacitor](https://capacitorjs.com). Il n'y a pas de serveur pour rediriger `/api`, donc le backend doit être en ligne en HTTPS et son adresse est donnée au build avec `API_BASE`.

Prérequis : Node.js, Java 21 (Gradle ne supporte pas encore Java 25 : `JAVA_HOME`), le SDK Android (`ANDROID_HOME`) et la cible Rust `wasm32-unknown-unknown`.

```bash
npm install                                          # le projet Android est dans android/
API_BASE=https://api.exemple.tn npm run apk          # sans slash final
```

L'APK de test est `android/app/build/outputs/apk/debug/app-debug.apk`. Pour une version à publier, ouvrir le projet avec `npx cap open android` puis *Build > Generate Signed Bundle / APK*.

Côté backend, autoriser l'origine de l'application : `CORS_ORIGINS=http://localhost` (ou `https://localhost` si `androidScheme` est `https`) (voir `Stockio-backend`). Sans `API_BASE`, le build garde `/api` et fonctionne comme avant, derrière Trunk ou nginx.
