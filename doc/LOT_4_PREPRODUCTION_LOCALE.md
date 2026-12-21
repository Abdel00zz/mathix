# Lot 4 — Préproduction locale

Le [scénario automatisé](../scripts/preprod.mjs) vérifie la version distribuée de Mathix avec deux navigateurs logiques séparés dans Microsoft Edge. Chaque parcours utilise un nouveau compte élève fictif et un code administrateur aléatoire. Les quatre classes du catalogue restent inchangées.

## Reproduire

Depuis la racine, avec les dépendances de développement installées et Microsoft Edge disponible, lancer `npm run test:preprod`. Pour utiliser une installation locale de Chrome, définir `MATHIX_BROWSER=chrome`. La validation décrite ici a été exécutée avec Edge et Playwright Core.

La commande reconstruit `dist/` puis en fait une copie temporaire. Elle y ajoute les fonctions Node, le serveur local et les règles de routage. Le serveur écoute sur un port éphémère de `127.0.0.1` et utilise une mémoire neuve à chaque lancement. Le navigateur utilise des profils temporaires. Les requêtes externes de l’application sont bloquées. Le script supprime la copie de test en fin d’exécution.

## Parcours vérifiés

| Étape | Contrôle |
|---|---|
| Démarrage | Vérifier le moteur attendu dans la réponse de santé, le stockage en mémoire et le calcul de l’interface dans le navigateur. |
| Studio | Se connecter, renouveler la session, ouvrir le quiz de rotation, modifier le JSON, contrôler l’aperçu et publier deux questions fictives. |
| Élève | Créer un compte par téléphone, choisir la 1re bac sciences mathématiques, ouvrir la révision Express et vérifier que le quiz affiche le texte publié dans Studio. |
| Coupure | Couper le réseau du profil élève avant la première réponse. Contrôler dans IndexedDB le propriétaire de la file et les 50 % de progression, puis vérifier que le serveur n’a pas encore reçu la réponse. |
| Reprise | Recharger sans réseau via le service worker. Retrouver la deuxième question, rétablir le réseau, observer 50 % sur le serveur et attendre que la file soit vide. |
| Accusé de réception perdu | Terminer le quiz. Laisser le serveur enregistrer la tentative, supprimer la réponse réseau et déclencher la reconnexion. Exiger le même identifiant, la même réponse et la même révision. |
| Suivi | Contrôler dans l’API du suivi Studio une seule tentative et un score de 100 %. Vérifier la déconnexion et la reconnexion par téléphone via l’API avec les mêmes résultats. |
| Mise à jour PWA | Changer la version du service worker uniquement dans la copie de test. Attendre le changement de contrôleur et vérifier que le nouveau service worker confirme la disponibilité des ressources et que le résultat serveur est inchangé. |

Le mode libre est activé via l’API administrateur dans le magasin fictif pour accéder au quiz sans imposer un temps de lecture. Les deux questions servent à tester l’enregistrement et la reprise. Cette simulation ne valide pas les seuils pédagogiques de déverrouillage.

## Redémarrage

Après un redémarrage, les publications et la progression sont réinjectées par HTTP puis relues. Chaque import est soumis deux fois avec le même identifiant et ne produit qu’une seule révision. Les sessions et les accusés de réception restent propres à chaque processus.

## Portée des résultats

La simulation couvre les fonctions Node locales et le navigateur. Elle ne mesure ni l’assemblage distant de Vercel, ni la persistance Firestore ou Redis, ni la connexion Google. Aucun déploiement n’a été effectué. Le repli JavaScript a été retiré.
