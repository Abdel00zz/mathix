# Configurer Vercel et Firebase (manuellement)

Ce guide explique comment mettre en production **Mathix** avec :

- **Firebase**, projet `mathix-5a799` : connexion Google et base Firestore ;
- **Vercel** : hébergement du site et des fonctions `/api/*`.

Comptez environ 20 minutes. Suivez les étapes dans l'ordre et cochez au fur et à mesure.

> **Règle d'or.** Une clé privée, un jeton ou un mot de passe ne va **jamais** dans le dépôt Git, dans un message ou dans une capture d'écran. Il va uniquement dans les réglages de Vercel. Le fichier `.gitignore` exclut déjà `*firebase-adminsdk*.json` et `*service-account*.json`.

---

## Vue d'ensemble

```
Navigateur ──(/api/auth, /api/sync)──► Vercel Functions ──(compte de service)──► Firestore
    └──(bouton Google seulement)──► fenêtre Google ──► preuve d'identité ──► /api/auth
```

Le navigateur ne parle jamais directement à Firestore. Google n'est appelé que lorsque l'élève appuie sur « Continuer avec Google » : le serveur échange alors la preuve d'identité contre la session du site. Un bloqueur de publicité peut donc gêner ce bouton, jamais la connexion par téléphone ni la sauvegarde.

### Connexion des élèves

| Étape | Ce que fait le serveur (`/api/auth`, portée `student`) |
|---|---|
| L'élève écrit son numéro | `lookup` : le numéro a-t-il déjà un compte ? |
| Oui | L'écran demande seulement le mot de passe : `login` |
| Non | L'écran demande le prénom, le nom et un mot de passe : `register` |
| Google | `google` : première fois ou retour, c'est le même bouton |

La session dure 180 jours et se prolonge à chaque visite. Elle s'arrête si l'élève se déconnecte, si son mot de passe est changé ou si son compte est supprimé. Une panne du serveur ou du réseau ne déconnecte personne. Les règles (numéros marocains, mots de passe, durées, essais permis, messages en français et en arabe) sont écrites une seule fois, dans `engines/rust/json_engine/src/account.rs`.

Le site fonctionne sans configuration particulière, mais **la progression des comptes « téléphone » n'est conservée durablement que si les fonctions Vercel disposent d'un stockage**. Deux possibilités :

- **Recommandé :** un compte de service Firebase (étapes 2.4 et 3.2) ;
- **ou** une base Upstash Redis (étape 3.3).

---

## 1. Prérequis

- [ ] Un compte Google **propriétaire** (ou éditeur) du projet Firebase `mathix-5a799`.
- [ ] Un compte Vercel ayant accès au projet du site.
- [ ] Node.js 24 et le dépôt à jour de la branche `main`. Nécessaire seulement pour la méthode en ligne de commande.

---

## 2. Firebase

Console : <https://console.firebase.google.com/project/mathix-5a799>

### 2.1 Base Firestore

1. Menu **Build → Firestore Database**.
2. Si aucune base n'existe, cliquez sur **Créer une base de données** :
   - mode **production** ;
   - emplacement en Europe, par exemple `eur3` ou `europe-west1`. Il ne peut plus être changé ensuite.
3. Gardez la base nommée `(default)`.

### 2.2 Connexion Google

1. **Build → Authentication → Méthode de connexion**.
2. Activez **Google** et choisissez l'adresse e-mail d'assistance.
3. Onglet **Paramètres → Domaines autorisés**. Ajoutez chaque domaine qui sert le site :
   - `mathix-eight.vercel.app`
   - votre domaine personnalisé, s'il y en a un
   - `localhost` (en principe déjà présent)

> Sans cette étape, la connexion échoue avec l'erreur `auth/unauthorized-domain`.

### 2.3 Règles de sécurité et index

Les fichiers de référence sont dans le dépôt :

- `firestore.rules` : qui peut lire et écrire quoi ;
- `firestore.indexes.json` : allège l'indexation des gros champs de progression.

**Méthode A, ligne de commande (recommandée, déploie les deux) :**

```bash
npm install -g firebase-tools
```

```bash
firebase login
```

```bash
firebase deploy --only firestore:rules,firestore:indexes
```

Lancez ces commandes depuis la racine du dépôt. Le projet `mathix-5a799` est déjà défini dans `.firebaserc`.

**Méthode B, console (règles seulement) :**

1. **Firestore Database → Règles**.
2. Remplacez tout le contenu par celui de `firestore.rules`.
3. Cliquez sur **Publier**.

Les index sont facultatifs. Pour les poser à la main, allez dans **Firestore Database → Index → Exemptions de champ unique** et désactivez l'indexation des champs suivants de la collection `students` :

- `progressRevision`
- `progressQuiz`
- `progressExercises`
- `progressCore`
- `summary`

**Ce que les règles autorisent :**

| Chemin | Accès |
|---|---|
| `platform/public` | lecture d'un seul document par tous ; aucune écriture côté client |
| `students/{uid}` | lecture et écriture par l'élève propriétaire uniquement, champs contrôlés ; ni liste ni suppression |
| `platform_admin/*` | aucun accès client (réservé aux fonctions serveur) |
| tout le reste | refusé |

### 2.4 Clé du compte de service (pour Vercel)

1. ⚙ **Paramètres du projet → Comptes de service**.
2. Onglet **SDK Admin Firebase** → **Générer une nouvelle clé privée** → **Générer la clé**.
3. Un fichier `mathix-5a799-firebase-adminsdk-xxxxx.json` est téléchargé. Gardez-le hors du dépôt. Vous en utiliserez deux valeurs :
   - `client_email`, par exemple `firebase-adminsdk-xxxxx@mathix-5a799.iam.gserviceaccount.com`
   - `private_key`, qui commence par `-----BEGIN PRIVATE KEY-----`
4. Une fois l'étape 3 terminée, supprimez le fichier de votre ordinateur, ou rangez-le dans un gestionnaire de mots de passe.

> Ancienne clé compromise ou inutile ? Supprimez-la dans **Google Cloud Console → IAM → Comptes de service → (le compte) → Clés**.

---

## 3. Vercel

Tableau de bord : <https://vercel.com/dashboard> → projet du site.

### 3.1 Réglages de build

Ces réglages sont déjà dans `vercel.json`. Vérifiez simplement qu'ils ne sont pas écrasés dans **Settings → Build and Deployment** :

| Réglage | Valeur |
|---|---|
| Framework Preset | **Other** |
| Build Command | `node scripts/build.mjs --dist` |
| Output Directory | `dist` |
| Node.js Version | **24.x** |
| Production Branch | `main` (dans **Settings → Git**) |

### 3.2 Variables d'environnement

Allez dans **Settings → Environment Variables**. Pour chaque ligne, cochez **Production** et **Preview**, puis cliquez sur **Save**.

| Nom | Valeur | Obligatoire |
|---|---|---|
| `FIREBASE_PROJECT_ID` | `mathix-5a799` | conseillé (valeur par défaut identique) |
| `FIREBASE_CLIENT_EMAIL` | le `client_email` du JSON | **oui** |
| `FIREBASE_PRIVATE_KEY` | le `private_key` du JSON, de `-----BEGIN PRIVATE KEY-----` à `-----END PRIVATE KEY-----` inclus | **oui** |
| `AUTH_SECRET` | une chaîne aléatoire d'au moins 32 caractères | **fortement conseillé** |
| `ADMIN_PASSCODE_HASH` | `sel:hash` produit par `node scripts/hash-admin-passcode.mjs` | **oui** (sécurité de la console admin) |

Comment remplir ces valeurs :

- **`FIREBASE_PRIVATE_KEY`** : collez la valeur telle qu'elle apparaît dans le JSON, avec les `\n`, ou avec de vrais retours à la ligne. Le code accepte les deux et retire les guillemets éventuels.
- **`AUTH_SECRET`** : il signe les sessions des élèves. Pour en générer un :

  ```bash
  openssl rand -hex 32
  ```

  Sans lui, un secret est créé et stocké automatiquement. Le fixer évite de déconnecter tout le monde si ce stockage est réinitialisé.
- **`ADMIN_PASSCODE_HASH`** : l'empreinte du code de la console admin. Sur votre machine :

  ```bash
  node scripts/hash-admin-passcode.mjs
  ```

  Le script demande le nouveau code (12 caractères au moins, masqué à la saisie) et affiche `ADMIN_PASSCODE_HASH=sel:hash`. Collez la partie après `=` dans Vercel, puis redéployez. Dès que la variable existe, seul ce code ouvre la console. Sans elle, l'ancienne empreinte écrite dans le dépôt public sert encore de repli : il faut donc la définir et choisir un **nouveau** code.

### 3.3 Variante : Upstash Redis

Utile en plus, ou à la place du compte de service.

1. **Storage** (ou **Marketplace**) → **Upstash Redis** → **Create** → reliez-le au projet.
2. Vercel ajoute tout seul `KV_REST_API_URL` et `KV_REST_API_TOKEN`. Le code lit aussi `UPSTASH_REDIS_REST_URL` et `UPSTASH_REDIS_REST_TOKEN`.

### 3.4 Redéployer

Les variables ne s'appliquent **qu'aux nouveaux déploiements** :

1. **Deployments** → dernier déploiement de **Production** → menu **⋯** → **Redeploy**.
2. Ou bien poussez un commit sur `main`.

---

## 4. Vérifier

Ouvrez <https://mathix-eight.vercel.app/api/health>.

Le JSON renvoyé dépend de la configuration :

| Configuration | `persistence` | `firestore` | `redis` |
|---|---|---|---|
| Compte de service (étape 3.2) | `firestore` | `rw-admin` | `off` |
| Compte de service + Redis | `firestore+redis` | `rw-admin` | `connected` |
| Redis seul | `redis` | `off` | `connected` |
| **Rien de configuré** ⚠️ | `firestore-user+memory` | `direct-client+user-jwt` | `off` |

Le résultat attendu avec le compte de service :

```json
{ "ok": true, "persistence": "firestore", "firestore": "rw-admin", "firestoreReachable": true }
```

Puis un test réel :

1. Connectez-vous avec un compte Google, faites une question de quiz, rechargez la page : la progression est conservée.
2. Ouvrez le site sur un autre appareil avec le même compte : la progression y apparaît.
3. Faites de même avec un compte « téléphone ».

---

## 5. Dépannage

| Symptôme | Cause probable | Solution |
|---|---|---|
| `auth/unauthorized-domain` à la connexion | Domaine absent de la liste | Étape 2.2 |
| La fenêtre Google se ferme sans rien faire | Fenêtre bloquée par le navigateur ou par une extension | Autorisez les fenêtres pop-up pour le site, ou entrez avec le numéro de téléphone |
| `/api/health` → `"firestore": "direct-client+user-jwt"` | Variables absentes, ou pas de redéploiement | Étapes 3.2 et 3.4 |
| `/api/health` → `"ok": false`, `firestoreReachable: false` | Clé mal collée, révoquée, ou mauvais projet | Recollez `FIREBASE_PRIVATE_KEY` en entier (avec les lignes BEGIN/END), vérifiez `FIREBASE_CLIENT_EMAIL`, redéployez |
| Erreur `invalid_grant` dans les logs Vercel | Clé supprimée, ou horloge du jeton invalide | Générez une nouvelle clé (étape 2.4) |
| Progression des comptes « téléphone » perdue après un moment | Aucun stockage durable (mode `memory`) | Étape 3.2 ou 3.3 |
| `redis: "degraded"` | URL ou jeton Upstash invalide | Reliez à nouveau la base Upstash au projet |

Les logs des fonctions se trouvent dans Vercel : **Project → Logs**, filtre `/api/`.

---

## 6. Sécurité et entretien

- **Rotation :** changez la clé du compte de service si elle a pu fuiter. Générez la nouvelle, mettez à jour Vercel, redéployez, puis supprimez l'ancienne dans Google Cloud.
- **Jetons Vercel :** révoquez tout jeton partagé par erreur dans **Account Settings → Tokens**.
- **Règles :** après toute modification de `firestore.rules`, redéployez (étape 2.3). Les règles en ligne ne se mettent pas à jour toutes seules.
- **Index :** la base n'a besoin d'aucun index composite. `firestore.indexes.json` ne contient que des exemptions pour alléger l'écriture.
