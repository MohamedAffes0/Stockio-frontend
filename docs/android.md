# Application Android (APK)

[← README du frontend](../README.md)

L'APK embarque le build du frontend (`dist/`) dans une WebView avec [Capacitor](https://capacitorjs.com). Il n'y a pas de serveur pour rediriger `/api` : le backend doit être joignable depuis le téléphone, et son adresse est donnée au build avec `API_BASE`.

## Prérequis

- Node.js, Rust avec la cible `wasm32-unknown-unknown` et Trunk ;
- **Java 21** (`JAVA_HOME`) : Gradle ne supporte pas encore Java 25 ;
- le SDK Android (`ANDROID_HOME`).

## Construire

```bash
npm install                                     # le projet Android est dans android/
API_BASE=http://192.168.1.20:3000 npm run apk   # sans slash final
```

`npm run apk` fait `trunk build --release`, `cap sync android` puis `gradlew assembleDebug`. L'APK de test est `android/app/build/outputs/apk/debug/app-debug.apk`. Pour une version à publier : `npx cap open android` puis *Build > Generate Signed Bundle / APK* (les clés `*.keystore` et `*.jks` sont ignorées par git).

## Installer sur le téléphone

```bash
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
```

Par USB (débogage USB activé) ou en sans fil (Android 11 et plus : *Options pour les développeurs > Débogage sans fil*, puis `adb pair` et `adb connect`). Le téléphone doit être sur le même réseau que le backend.

## Configuration

`capacitor.config.json` :

| Clé | Valeur | Pourquoi |
|---|---|---|
| `appId` | `tn.stockio.app` | identifiant de l'application |
| `webDir` | `dist` | dossier du build Trunk |
| `server.androidScheme` | `http` | l'application s'ouvre en `http://localhost` ; en `https`, Android bloque les images et appels vers un backend en `http` (contenu mixte) |
| `server.cleartext`, `android.allowMixedContent` | `true` | autorisent le HTTP en clair |

`android/app/src/main/AndroidManifest.xml` porte aussi `android:usesCleartextTraffic="true"`, nécessaire pour appeler un backend en HTTP sur le réseau local. **Avec un backend en HTTPS**, on peut repasser `androidScheme` à `https` et retirer ces autorisations.

## Backend

Le backend doit autoriser l'origine de l'application avec `CORS_ORIGINS` (voir son README) :

```
CORS_ORIGINS=http://localhost            # androidScheme http
CORS_ORIGINS=https://localhost           # androidScheme https
```

Pour un backend lancé avec Docker, `BACKEND_HOST=0.0.0.0` dans le `.env` du dossier parent l'ouvre au réseau local, et le pare-feu doit laisser passer le port 3000.

## Icône

L'icône est le logo : fond vert `#33402A` et carton clair. Elle est dans `android/app/src/main/res/mipmap-*` (icône adaptative, carrée et ronde) et `values/ic_launcher_background.xml`.
