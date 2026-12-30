# GUIDE RÉVISION EXPRESS V2
### Feuille de route : d'un exemplaire à une fiche rectifiée, illustrée et parfaitement rédigée

Ce guide s'adresse au robot (ou à l'auteur) qui reçoit **un exemplaire** d'une révision, sur
**n'importe quel chapitre**, et doit en faire une meilleure version : juste, conforme au programme,
visuelle, courte et claire pour un élève marocain.

> **L'objectif.** L'élève ne relit pas un résumé. Il **voit** l'idée, **retrouve** le résultat, **s'en sert**
> dans un exercice, puis **sait dire** ce qu'il maîtrise.

| Pour… | Lire |
|---|---|
| savoir quoi faire, dans quel ordre | ce guide, du début à la fin |
| écrire le JSON sans erreur | [FORMAT_EXPRESS.md](FORMAT_EXPRESS.md) |
| dessiner une figure | [Atelier.md](Atelier.md), parties 3, 4 et 14 ; [RASM.md](RASM.md) |
| un détail : titres (§ 5), paragraphes (§ 6), trous (§ 7), notations (§ 10), tableaux (§ 11), lexique et dictionnaire arabe (§ 13, annexe B) | [GUIDE_REVISION_EXPRESS.md](GUIDE_REVISION_EXPRESS.md) |

L'ancien guide nomme les blocs d'un format plus ancien. Voici comment les écrire aujourd'hui :

| Dans l'ancien guide | Dans une fiche express |
|---|---|
| `intro` en tête de section | une `idee` sans titre |
| `text` avec un titre | une `idee` avec `title` |
| `cela_permet_de` | un `cadre` intitulé « Cela permet de » |
| `\qst{…}` | le champ `enonce` d'une `application` |
| `\etape{Titre}` | une entrée de `etapes`, avec son `titre` |
| `\begin{itemize}` | `{ "t": "ul", "items": […] }` |

## Sommaire

1. [En bref](#1-en-bref)
2. [Sur quoi s'appuie la méthode](#2-sur-quoi-sappuie-la-méthode)
3. [Étape 1 : diagnostiquer l'exemplaire](#3-étape-1--diagnostiquer-lexemplaire)
4. [Étape 2 : fixer le contenu](#4-étape-2--fixer-le-contenu)
5. [Étape 3 : dresser la carte des idées](#5-étape-3--dresser-la-carte-des-idées)
6. [Étape 4 : construire le parcours](#6-étape-4--construire-le-parcours)
7. [Étape 5 : mettre en images](#7-étape-5--mettre-en-images)
8. [Étape 6 : choisir et corriger les exercices](#8-étape-6--choisir-et-corriger-les-exercices)
9. [Étape 7 : rédiger](#9-étape-7--rédiger)
10. [Étape 8 : assembler, contrôler, livrer](#10-étape-8--assembler-contrôler-livrer)
11. [Exemple complet, avant et après](#11-exemple-complet-avant-et-après)
12. [Grille de notation](#12-grille-de-notation)
13. [Consigne prête à copier](#13-consigne-prête-à-copier)
14. [Sources](#14-sources)

---

## 1. En bref

**On reçoit** : la classe, le chapitre et un exemplaire (fiche JSON existante, PDF, photo, texte de manuel).
**On rend** : la fiche JSON, ses figures `.tikz`, sa déclaration dans le chapitre et un compte rendu d'une page.

| Étape | Question à laquelle elle répond | On produit | On ne continue que si… |
|:-:|---|---|---|
| 1 | Que vaut l'exemplaire ? | un diagnostic : garder, corriger, couper, ajouter | chaque calcul a été refait |
| 2 | Que doit savoir l'élève, et rien de plus ? | la liste des attendus du programme | chaque attendu a une place prévue |
| 3 | Quelles sont les 5 à 9 idées du chapitre ? | la carte des idées | chaque idée tient en une phrase sans formule |
| 4 | Dans quel ordre les vivre ? | le plan : paragraphes, blocs, exercices | les titres se lisent comme un sommaire de manuel |
| 5 | Que faut-il voir ? | un scénario, puis une figure par idée forte | la figure muette suffit à deviner l'idée |
| 6 | Que faut-il savoir faire ? | des exercices types, corrigés pas à pas | l'idée de chaque exercice se dit en une phrase |
| 7 | Est-ce clair du premier coup ? | les textes français et arabes | aucune phrase n'a besoin d'être relue |
| 8 | Est-ce juste et publiable ? | la fiche contrôlée et le compte rendu | aucune erreur, note d'au moins 85 sur 100 |

**Quand deux règles se contredisent**, la première de cette liste l'emporte :

1. l'exactitude mathématique ;
2. le programme officiel ;
3. la clarté pour l'élève ;
4. les réponses déjà enregistrées par les élèves ;
5. la beauté ;
6. la brièveté.

**Trois refus.**
- Rien d'inventé sans le dire. Un exercice ajouté est signalé dans le compte rendu.
- Rien de recopié. On s'inspire de l'organisation d'un manuel, jamais de ses phrases, de ses exercices ni de ses dessins.
- Rien de décoratif. Une figure, une couleur ou une phrase qui n'aide pas à comprendre s'enlève.

---

## 2. Sur quoi s'appuie la méthode

Chaque règle de ce guide vient d'un résultat de recherche ou d'une idée de didactique. Les références
complètes sont dans la partie [Sources](#14-sources).

### 2.1 Ce que dit la recherche sur l'apprentissage

| Résultat | Ce qu'on en fait dans la fiche |
|---|---|
| Parmi dix techniques comparées, **se tester** et **espacer** ses révisions arrivent en tête. Relire et surligner sont mal classés (Dunlosky et ses collègues, 2013). | Les résultats décisifs sont des trous. L'auto-évaluation renvoie au paragraphe à reprendre plus tard. |
| Une semaine après, un groupe qui s'est testé retient 61 % d'un texte, contre 40 % pour un groupe qui l'a seulement relu (Roediger et Karpicke, 2006). | L'élève cherche avant de voir. Un trou ne se place jamais à côté de sa réponse. |
| **Mélanger** les types d'exercices aide à choisir la bonne méthode : 61 % contre 38 % à un test un mois plus tard, dans 54 classes de collège (Rohrer et ses collègues, 2020). | Les derniers exercices mélangent les paragraphes. L'énoncé ne dit pas quel outil prendre. |
| Un débutant apprend mieux d'un **exemple corrigé** dont l'aide **diminue** peu à peu (Renkl, Atkinson, Sweller). | Premier exercice très guidé, dernier presque nu. |
| Expliquer une **erreur** aide surtout les élèves fragiles (Barbieri et Booth, 2016). | Un « Attention » par erreur fréquente, avec un contre-exemple. |
| **Chercher un problème avant le cours** aide, si le cours vient juste après (Sinha et Kapur, 2021 : 53 études, effet moyen). Chez les plus jeunes, l'effet s'inverse. | Le paragraphe s'ouvre sur un besoin réel, puis donne vite la réponse. |
| Partir du **concret**, puis dépouiller vers le symbole (Bruner ; Fyfe et ses collègues, 2014). | Situation, puis dessin, puis formule. Dans cet ordre. |

**Neurosciences.** Stanislas Dehaene résume l'apprentissage par quatre piliers. Chacun a sa traduction :

| Pilier | Dans la fiche |
|---|---|
| Attention | une idée à la fois, une seule couleur vive, rien qui bouge sans raison |
| Engagement actif | des trous et des exercices, pas une lecture |
| Retour sur erreur | la correction complète est à un geste ; les pièges sont expliqués |
| Consolidation | « Je sais… » et « Revoir », puis le quiz du chapitre quelques jours après |

On n'écrit pas de version « visuelle » et de version « auditive » : aucune preuve solide ne soutient
l'adaptation aux « styles d'apprentissage » (Pashler et ses collègues, 2008). **Tous** les élèves reçoivent l'image *et* la formule.

### 2.2 Ce que dit la didactique des mathématiques

| Auteur | Idée | Question à poser à chaque paragraphe |
|---|---|---|
| **Duval** | On comprend une notion quand on passe d'une écriture à une autre : formule, courbe, tableau, phrase. | Passe-t-on du calcul au dessin, **et** du dessin au calcul ? |
| **Brousseau** | Un savoir répond à un problème. Si l'aide donne la réponse, l'élève n'apprend plus (effet Topaze). | Quel besoin ? La réponse du trou est-elle soufflée ? |
| **Bachelard, Brousseau** | Une connaissance vraie hier devient un obstacle aujourd'hui. | Quelle habitude devient fausse ici ? |
| **Vergnaud** | L'élève agit avec des règles qu'il ne dit pas, parfois fausses. | Quelle règle fausse applique-t-il ? |
| **Chevallard** | Une méthode va avec un type de tâche et une justification. | Pour quelle tâche ? Pourquoi cela marche ? |
| **Douady** | Une notion est d'abord un outil, puis un objet. Changer de cadre fait avancer. | L'a-t-on utilisée avant de la nommer ? |

### 2.3 Quand une animation aide-t-elle vraiment ?

En moyenne, une animation fait à peine mieux qu'une image fixe (Berney et Bétrancourt, 2016 : effet faible, 0,23).
L'avantage devient net quand **le mouvement est lui-même ce qu'il faut comprendre** (Ploetzner et ses
collègues, 2020). Mayer et Tversky disent comment la dessiner. D'où cinq règles :

1. **On anime un changement** : une corde qui glisse, un angle qui tourne, une somme qui se range. Un objet immobile reste une image fixe.
2. **Des étapes, pas un film** : deux à quatre étapes, une phrase chacune, que l'élève rejoue.
3. **Le texte touche le dessin** : l'étiquette est sur l'objet, la phrase juste dessous.
4. **On enlève tout le reste** : ni décor, ni grille inutile.
5. **On montre où regarder** : le bleu change de place d'une étape à l'autre.

### 2.4 Ce qu'on retient des plateformes et des manuels

| Référence | Ce qu'elle montre | Ce qu'on en garde |
|---|---|---|
| **Khan Academy** | chaque savoir-faire a son niveau de maîtrise, qui peut redescendre | l'auto-évaluation par savoir-faire, jamais une note globale |
| **Brilliant** | on résout avant de lire ; des questions qui s'enchaînent, sans vidéo | un besoin, une image, une question à la fois |
| **3Blue1Brown** | l'idée se voit avant la formule | la figure racontée, puis son bilan en une formule |
| **Kartable, SchoolMouv** | cours, fiche, quiz et corrigé détaillé, alignés sur le programme | un attendu, un paragraphe, un exercice corrigé |
| **Sésamath** | activités, cours et méthodes, entraînement, approfondissement, « Je teste mes connaissances » | l'ordre du parcours et l'auto-évaluation finale |
| **Nathan** (Hyperbole) | le cours en face des savoir-faire | la méthode juste à côté du résultat |
| **Ellipses** (Méthodix, Méthod') | une entrée par méthode, puis des exercices corrigés | des titres de méthode à l'infinitif |
| **CQFD** | des titres sobres, une rédaction dense et exacte | le style des titres « A. » |
| **Manim** | un calcul se transforme sous les yeux | `devient`, `trace`, `pulse` dans nos figures |

Ces lignes décrivent ce que ces ressources disent d'elles-mêmes, non une preuve d'efficacité. Pour un
autre éditeur (Vuibert, Hatier, Bordas…), ouvrir le livre avant d'en parler.

---

## 3. Étape 1 : diagnostiquer l'exemplaire

**But.** Savoir ce que vaut l'exemplaire avant d'écrire une ligne.

1. **Lire trois fois** : en entier pour le fil, avec un crayon pour les hypothèses, puis comme un élève qui ne connaît pas le mot.
2. **Refaire chaque calcul par programme** : dérivées, limites, valeurs, probabilités. Un résultat faux recopié devient une erreur apprise.
3. **Mesurer**, si l'exemplaire est déjà une fiche : `node scripts/check-revision.mjs <fiche.json>`.
4. **Trier** chaque élément dans ce tableau.

| Verdict | Quand | Exemple |
|---|---|---|
| **Garder** | juste, clair, utile | un bon exemple chiffré |
| **Corriger** | une valeur, une hypothèse ou un mot est faux | $q\neq1$ oublié |
| **Réécrire** | juste, mais dur à lire | une phrase de 35 mots |
| **Couper** | doublon, hors programme, remplissage | « Il est important de noter que… » |
| **Ajouter** | un attendu, un piège, une image ou une méthode manque | aucune figure pour l'idée centrale |

**Les douze défauts à chercher :**

1. une hypothèse absente (continuité, $a>0$, intervalle ouvert ou fermé) ;
2. une réciproque fausse laissée dans l'ombre ;
3. un exemple qui ne correspond pas au résultat qu'il suit ;
4. un résultat sans aucun usage ;
5. une définition plus longue que l'idée ;
6. un titre en forme de question, ou qui ne dit pas la notion ;
7. une correction d'un seul bloc ;
8. un trou dont la réponse se lit à côté ;
9. un renvoi à un chapitre que l'élève n'a pas encore vu ;
10. une figure qui répète la formule ;
11. deux mots pour la même chose ;
12. une notation étrangère au manuel marocain.

> **Si l'exemplaire est déjà en ligne**, des élèves y ont répondu. Un trou garde son nom, un bloc garde son
> `rang`, les phrases « Je sais… » gardent leur ordre. Copier l'ancienne fiche avant de commencer : elle servira au contrôle.

**Porte de sortie.** Le diagnostic tient en une page. Chaque « corriger » donne l'ancienne valeur et la bonne.

---

## 4. Étape 2 : fixer le contenu

**But.** Tout le programme, rien que le programme.

- **2e bac** : lire la partie du chapitre dans [doc/programme/2eme-bac.json](../programme/2eme-bac.json). Chaque attendu officiel y a son paragraphe.
- **1re bac Sc. Math** : même chose avec [doc/programme/1ere-bac-sc-math.json](../programme/1ere-bac-sc-math.json).
- **Autre classe** : prendre le programme officiel de la classe. S'il manque, le demander ; ne pas le deviner.

| Pour chaque attendu, écrire | Exemple |
|---|---|
| le contenu ou la capacité | « Déterminer la limite d'une suite $u_{n+1}=f(u_n)$ » |
| le paragraphe qui le traitera | F |
| l'exercice qui le fait travailler | étude de $u_{n+1}=\sqrt{u_n+2}$ |
| ce que l'élève sait déjà | continuité, récurrence, sens de variation |

**Trois frontières.**
- *En avant* : aucune notion d'un chapitre suivant, même dans une figure.
- *Au-dessus* : un résultat plus fort que l'attendu se nomme « prolongement », ou ne s'écrit pas.
- *À côté* : un vocabulaire étranger au programme se remplace (« terme dominant » devient « terme de plus haut degré »).

**Adapter au niveau.** Le même chapitre ne s'écrit pas pareil partout :

| | Collège, tronc commun | Sciences expérimentales, PC, SVT | Sciences mathématiques |
|---|---|---|---|
| Entrée | objet ou geste | situation physique, courbe | question mathématique |
| Preuve | on voit pourquoi | l'idée de la preuve, en une ligne ou une figure | la démonstration, découpée |
| Exercices | un pas à la fois | type baccalauréat, situations réelles | théoriques, avec réinvestissement |
| Écriture | phrases, peu de symboles | symboles usuels | quantificateurs exacts |

**Porte de sortie.** Aucun attendu sans paragraphe, aucun paragraphe sans attendu.

---

## 5. Étape 3 : dresser la carte des idées

**But.** Trouver les **5 à 9 idées** qui portent le chapitre. Tout le reste en découle.

Une idée n'est pas un théorème : c'est ce qu'un bon élève *a dans la tête* quand il lit le théorème.

| Théorème | Idée |
|---|---|
| Théorème des valeurs intermédiaires | Une courbe sans saut ne passe pas d'un côté à l'autre d'une hauteur sans la toucher. |
| Théorème des accroissements finis | À un moment du trajet, le compteur affiche exactement la vitesse moyenne. |
| $e^{i\theta}\,e^{i\theta'}=e^{i(\theta+\theta')}$ | Multiplier, c'est tourner. |
| Formule des probabilités totales | On suit chaque chemin de l'arbre, puis on ajoute. |

Pour chaque idée, remplir sept lignes :

| Ligne | Question | Exemple : somme d'une suite géométrique |
|---|---|---|
| **Idée** | En une phrase, sans formule ? | Décalée d'une case, la somme se superpose presque à elle-même. |
| **Image** | Que voit-on bouger ? | Deux rangées de cases ; les cases communes s'éliminent. |
| **Formule** | Quelle est la ligne à retenir ? | $(1-q)S=1-q^{n+1}$ |
| **Pourquoi** | La preuve en un geste ? | On calcule $S-qS$. |
| **Usage** | Quelle question d'examen s'en sert ? | calculer un total, sa limite |
| **Piège** | Quelle erreur revient ? | compter $n$ termes au lieu de $n+1$ |
| **Appui** | Que faut-il déjà savoir ? | $u_n=u_0\,q^n$ |

Une ligne « Image » vide pour une idée centrale annonce une fiche sans vision : chercher encore, ou consulter la
[banque d'images](#75-banque-dimages-par-chapitre).

**Porte de sortie.** Lue seule, la colonne « Idée » raconte le chapitre à quelqu'un qui ne fait pas de maths.

---

## 6. Étape 4 : construire le parcours

**But.** Ranger les idées en paragraphes, et chaque paragraphe en moments.

### 6.1 Les moments d'un paragraphe

| Moment | L'élève se dit | Bloc | Longueur |
|---|---|---|---|
| 1. **Besoin** | « Pourquoi faire ? » | `idee` sans titre | 1 ou 2 phrases |
| 2. **Image** | « Ah, je vois. » | figure racontée, dans ce bloc ou le suivant | 2 à 4 étapes |
| 3. **Énoncé** | « Voilà la règle. » | `idee` titrée, formule encadrée, 1 à 3 trous | 1 phrase et 1 formule |
| 4. **Pourquoi** | « Donc c'est vrai. » | `idee` « Démonstration », ou le bilan de la figure | 2 à 4 lignes |
| 5. **Méthode** | « Je fais comment ? » | `cadre` « Méthode : Résoudre… » | 3 à 5 étapes à l'infinitif |
| 6. **Application** | « J'essaie. » | `application` | énoncé, puis 2 à 5 étapes |
| 7. **Piège** | « J'allais me tromper. » | `cadre` « Attention » | 1 contre-exemple |
| 8. **Usage** | « Ça sert à cela. » | `cadre` « Cela permet de » | 2 ou 3 puces |

Les huit moments ne sont pas obligatoires partout. Les **deux à quatre résultats vedettes** du chapitre les
reçoivent presque tous. Un résultat secondaire se contente de l'énoncé et d'une application.

### 6.2 L'aide diminue

| Place dans la fiche | Exercice | Trous |
|---|---|---|
| juste après le résultat | une seule idée, données simples | l'étape décisive |
| milieu du paragraphe | exercice type du baccalauréat | le choix de l'outil et le résultat |
| fin de la fiche | l'énoncé mélange deux ou trois paragraphes | la première décision et la conclusion |

Une fiche complète a au moins **un moment où l'élève choisit** entre plusieurs outils : un petit tableau
« Je vois… / je pense à… », comme « Choisir l'écriture adaptée » dans la fiche des nombres complexes.

### 6.3 Repères de taille

Ces nombres viennent des fiches les mieux illustrées de l'application. Ce sont des repères, pas des quotas.

| | Chapitre court | Chapitre long |
|---|:-:|:-:|
| paragraphes « A. » | 4 à 6 | 7 à 11 |
| idées fortes avec figure | 4 à 8 | 12 à 20 |
| exercices corrigés | 6 à 10 | 14 à 27 |
| trous | 30 à 60 | 80 à 140 |
| phrases « Je sais… » | 4 à 6 | 7 à 9 |

Au-delà, proposer deux fiches.

### 6.4 Les titres

Partir de l'intitulé officiel, puis l'écrire comme un manuel : un nom pour une notion (« Suites
homographiques »), un infinitif pour une méthode (« Résoudre une équation du second degré »). Jamais de
question, sauf pour le titre d'une figure racontée.

Une formule s'écrit en LaTeX dans tous les titres, français et arabes : « Fonctions $\sqrt{x+a}$ et
$ax^3$ », jamais « √(x + a) et ax³ ». `check-revision.mjs` refuse une formule en texte simple.

La question posée au-dessus d'une figure suit la même règle : « Que fait $2x$ quand $x$ fait un
demi-tour ? », jamais « Que fait 2x ». Un intervalle s'écrit simplement `]-\infty\,;2[` : le moteur colle
lui-même le signe au crochet.

**Porte de sortie.** Lire seulement les titres : ils forment le sommaire d'un manuel, sans trou ni doublon.

---

## 7. Étape 5 : mettre en images

**But.** L'élève garde une image par idée forte. C'est le cœur de cette version.

### 7.1 Trois sortes de figures

| Sorte | Elle montre | Place | Combien |
|---|---|---|---|
| **Figure de résultat** | pourquoi le théorème est vrai | avant ou juste après l'énoncé | une par résultat vedette |
| **Figure d'exercice** | l'idée qui débloque l'exercice | dans la correction, à l'étape décisive | une pour deux ou trois exercices difficiles |
| **Figure de piège** | l'erreur, et ce qui la révèle | dans le cadre « Attention » | une ou deux par fiche |

Les fiches montrent souvent les résultats, rarement les **idées d'exercices**. C'est là qu'il faut inventer : l'élève
bloque sur la première ligne d'une solution, pas sur la formule.

### 7.2 Faut-il une figure ? Fixe ou animée ?

1. La figure ne fait que répéter la formule ? **Pas de figure.**
2. L'idée est une position, une forme, un rangement ? Dans l'énoncé ou la correction d'une application : **figure fixe.**
   Dans le cours : **figure racontée**, qui pose les objets un à un.
3. L'idée est un changement : on glisse, on tourne, on s'approche, on range ? **Figure racontée.**
4. Il faut plus de quatre étapes ? **Deux figures**, ou un cadre « Méthode ».

**Jamais de figure à régler.** Dans une fiche, un exercice ou un quiz, pas de curseur, de bouton, de case, ni de
point à déplacer. Un élève seul devant un curseur ne sait pas quoi chercher. L'animation, elle, montre le bon geste au
bon moment et dit ce qu'il faut voir. Dans le cours, une figure est donc **toujours racontée** ; une figure fixe ne sert
qu'à lire l'énoncé ou la correction d'une application. Le test `figures_racontees` le vérifie.

**Une figure racontée reste une figure de manuel**, pas un schéma d'explication :

- les axes portent $x$ et $y$ ; une courbe porte un nom court, $\mathcal C_f$, et seulement s'il y en a deux ;
- **aucune équation sur le dessin** : ni $y=x^2$, ni $f(x)=x^2-2x$. L'expression s'écrit dans la première phrase, dessous :
  « $f(x)=x^2-2x$ : en $a=-1$, la valeur est $M=3$. » ;
- les valeurs utiles se lisent sur les axes, au bout de tirets : $x_0$, $f(x_0)$, $a$, $b$, $\lambda$, $c$ ;
- un point plein appartient à la courbe, un point vide ne lui appartient pas ;
- aucun mot dans le dessin : ni « trop haut », ni « une seule solution ». La phrase le dit, dessous ;
- un seul grand dessin, aéré : on change de cas en le transformant, plutôt qu'en serrant (a), (b), (c) côte à côte ;
- le trait est classique, à la manière de [tikz.net](https://tikz.net) : un point qui parcourt la courbe, ses deux tirets vers
  les axes, une cote fine à deux pointes pour une longueur. Pas de décor : ni bille, ni marcheur, ni sol hachuré.

**La figure va dans le cadre de son résultat**, Définition ou Propriété, et reprend ses lettres ($a$, $b$, $m$, $M$, $\lambda$, $c$).
Elle s'ajoute à la fin du `body` comme un média : `{ "t": "figure", "kind": "media", "src": "figures/image_segment.tikz", … }`.
Avec `"float": "right"`, elle se place à côté du texte sur un ordinateur, et dessous sur un téléphone ou une tablette. Sans
`float`, elle est dessous partout : c'est le bon choix quand le cadre est long ou le dessin large. Les phrases du récit sont
composées en CMU Serif, comme les formules ; il n'y a rien à régler.

**Un seul style par leçon : le classique.** Deux lignes suffisent en tête du dessin : `\usetikzlibrary{classique}`, puis
`\repere[classique]{…}{…}`. Les axes sont noirs, la grille très fine, $x$ et $y$ au bout des flèches. La courbe étudiée est
`courbe` (bleue) ; le point qui bouge est `mobile` et ses tirets `report` (rouges) ; les tirets fixes sont `appui` (gris).
Un rouge de trop fait perdre l'idée : il ne sert qu'à ce que l'élève doit suivre des yeux.
`valeurs x={…}` et `valeurs y={…}` choisissent les nombres écrits ; toutes les graduations restent.
On enlève un nombre quand une courbe ou un tiret passe dessus, et `O=above left` déplace le « O ».

**Le mot « étape » ne s'écrit pas.** Ni dans les phrases, ni dans le titre, ni sur le dessin : l'élève voit un geste après
l'autre. La ligne `% etape` du code n'est jamais affichée.

Modèles, dans la leçon Continuité (2e bac Sciences expérimentales) :
[limite_point](../../public/data/2eme-bac-sc-ex/continuite/figures/limite_point.tikz),
[image_segment](../../public/data/2eme-bac-sc-ex/continuite/figures/image_segment.tikz) et
[valeur_intermediaire](../../public/data/2eme-bac-sc-ex/continuite/figures/valeur_intermediaire.tikz). Le test `figures_racontees`
contrôle leur style, leur place dans un cadre, et l'absence de mots et d'équations.

| On avait envie d'écrire | On raconte plutôt |
|---|---|
| un curseur $c$ que l'élève règle | $c$ grandit seul, s'arrête sur chaque cas, et la phrase nomme le cas |
| un point $M$ à déplacer | $M$ parcourt sa ligne et laisse sa trace |
| des boutons « cas 1, cas 2 » | une étape par cas, puis un bilan qui les compare |
| une figure de l'espace à tourner | un seul angle de vue bien choisi, et les objets paraissent un à un |

### 7.3 Le scénario avant le code

Écrire ces cinq lignes avant toute commande TikZ :

| Ligne | Exemple : somme et logarithme |
|---|---|
| **Question** (titre de la figure) | Pourquoi la somme dépasse-t-elle $\ln 5$ ? |
| **Départ** (ce qui est donné, en noir) | des rectangles d'aires $1$, $\frac12$, $\frac13$, $\frac14$ |
| **Geste** (ce qui change, en bleu) | la courbe de $\frac1x$ se trace sous les rectangles |
| **Preuve** (ce que l'œil constate) | l'aire bleue tient dans les rectangles |
| **Bilan** (la formule du cours) | $1+\frac12+\frac13+\frac14\geq\ln5$ |

**Le test muet.** Cacher les phrases. Si l'image ne laisse pas deviner l'idée, le dessin est à revoir, pas la phrase.

### 7.4 Cinq figures à copier

Elles se dessinent telles quelles : `npm test` le vérifie. Changer les nombres, garder la construction.

**Résultat : une formule qui sort d'un décalage.** Le terme avance, puis les termes communs s'éliminent.

<!-- figure : decalage -->
```tikz
%! vue -1.5:6.3 -0.35:2.75
%! description {La somme S et la somme qS, décalée d'une case : les termes communs s'éliminent}
% etape {On écrit la somme $S$ de quatre termes.} : d=0, e=0 | s=1 1.2s
% etape {On multiplie par $q$ : chaque terme avance d’une case.} : c=1 0.3s | d=1 2s
% etape {On soustrait : les termes communs s’éliminent.} : e=1 1.6s
% bilan {$(1-q)\,S=1-q^4$} : k=1 0.8s
\node[left,opacity=\s] at (-.2,2.1) {$S=$};
\node[left,opacity=\d] at (-.2,.4) {$qS=$};
\foreach \i/\a in {0/1,1/q,2/q^2,3/q^3} {
  \pgfmathsetmacro{\o}{\i==0 ? 1 : 1-.8*\e}
  \draw[rounded corners=3pt,fill=blue!8,opacity={\s*\o}] ({1.2*\i},1.7) rectangle ++(1,.8);
  \node[opacity={\s*\o}] at ({1.2*\i+.5},2.1) {$\a$};
}
\foreach \i/\a/\b in {0/1/q,1/q/q^2,2/q^2/q^3,3/q^3/q^4} {
  \pgfmathsetmacro{\o}{\i==3 ? 1 : 1-.8*\e}
  \draw[rounded corners=3pt,opacity={\c*\o}] ({1.2*(\i+\d)},{1.7-1.7*\d}) rectangle ++(1,.8);
  \node[opacity={\c*\o},devient={$\b$:\d}] at ({1.2*(\i+\d)+.5},{2.1-1.7*\d}) {$\a$};
}
\foreach \i in {1,2,3} \draw[gray,opacity=\e] ({1.2*\i+.1},.05) -- ({1.2*\i+.9},2.45);
\draw[blue,very thick,rounded corners=3pt,opacity=\k] (0,1.7) rectangle ++(1,.8);
\draw[blue,very thick,rounded corners=3pt,opacity=\k] (4.8,0) rectangle ++(1,.8);
```

**Résultat : une formule qui est une aire.** Le rectangle grandit, chaque bande est un terme de $(uv)'$.

<!-- figure : produit -->
```tikz
%! vue -0.9:5.6 -0.8:3.5
%! description {Un rectangle de côtés u et v ; quand les côtés grandissent, deux bandes s'ajoutent}
% etape {L’aire du rectangle est le produit $u\times v{.}$} : a=0, b=0 | r=1 1s
% etape {$u$ grandit : l’aire gagne la bande $\bleu{v\,\Delta u}{.}$} : a=1 1.6s
% etape {$v$ grandit : l’aire gagne la bande $\orange{u\,\Delta v}{.}$} : b=1 1.6s
% etape {Le coin est minuscule : on le néglige.} : c=1 1s
% bilan {$(uv)'=\bleu{u'v}+\orange{uv'}$} : k=1 0.8s
\fill[gray!12,opacity=\r] (0,0) rectangle (3.6,2.5);
\fill[blue!25,opacity={\a>0}] (3.6,0) rectangle ({3.6+.8*\a},2.5);
\fill[orange!35,opacity={\b>0}] (0,2.5) rectangle (3.6,{2.5+.6*\b});
\draw[thick,opacity=\r] (0,0) rectangle (3.6,2.5);
\draw[gray,dashed,opacity=\b] (3.6,3.1) -- (4.4,3.1) -- (4.4,2.5);
\fill[gray,opacity={.35*\b*(1-\c)}] (3.6,2.5) rectangle (4.4,3.1);
\node[below,opacity=\r] at (1.8,0) {$u$};
\node[left,opacity=\r] at (0,1.25) {$v$};
\node[below,blue,opacity=\a] at (4,0) {$\Delta u$};
\node[left,orange,opacity=\b] at (0,2.8) {$\Delta v$};
\node[opacity=\r] at (1.8,1.25) {$uv$};
```

**Idée d'exercice : « Montrer que $1+\frac12+\dots+\frac1n\geq\ln(n+1)$ ».** L'élève ne sait pas par où commencer ; la figure
lui dit de lire chaque terme comme une aire.

<!-- figure : harmonique -->
```tikz
%! vue -0.7:6.6 -0.75:3.3
%! description {Quatre rectangles d'aires 1, 1/2, 1/3 et 1/4, et la courbe de 1/x qui passe dessous}
% etape {Chaque terme de la somme est l’aire d’un rectangle.} : a=1 2.4s
% etape {La courbe de $\frac1x$ passe \bleu{dessous}.} : c=1 1.6s
% etape {L’aire sous la courbe est $\ln5{.}$} : s=1 1.2s
% bilan {$1+\frac12+\frac13+\frac14\geq\bleu{\ln5}$} : k=1 0.8s
\begin{tikzpicture}[x=1.15cm,y=2.6cm]
\fill[blue,opacity=.2*\s] (1,0) -- plot[domain=1:5,samples=60] (\x,{1/\x}) -- (5,0) -- cycle;
\foreach \i in {1,...,4} {
  \draw[thick,opacity={etale(\a,\i-1,4)}] (\i,0) rectangle ({\i+1},{1/\i});
}
\foreach \i/\t in {1/1,2/\frac12,3/\frac13,4/\frac14} \node[above,opacity={etale(\a,\i-1,4)}] at ({\i+.5},{1/\i}) {$\t$};
\draw[->,darkgray] (-.2,0) -- (5.6,0);
\draw[->,darkgray] (0,-.05) -- (0,1.22);
\draw[blue,very thick,trace=\c] plot[domain=.86:5.4,samples=80] (\x,{1/\x});
\foreach \i in {1,...,5} \node[below] at (\i,0) {$\i$};
\end{tikzpicture}
```

**Idée d'exercice : une infinité de termes, un total fini.** Les hauteurs quittent leur place et se posent bout à bout.

<!-- figure : rebonds -->
```tikz
%! vue -0.5:5.9 -1.75:2.9
%! description {Les hauteurs des rebonds d'une balle, posées bout à bout sur une règle de 2 mètres}
% etape {Chaque rebond monte \orange{moitié moins haut}.} : u=0 | g=1 2.4s
% etape {On pose les remontées bout à bout.} : r=1 0.5s | u=1 2.4s
% etape {Chaque barre prend la moitié de la place qui reste.} : m=1 1s
% bilan {La somme s’approche de $2$ m sans l’atteindre.} : k=1 0.8s
\draw[gray] (-.3,0) -- (5.4,0);
\foreach \i/\X/\W/\H/\A in {0/0/1.9/2.6/0,1/1.9/1.35/1.3/2.6,2/3.25/.95/.65/3.9,3/4.2/.67/.325/4.55} {
  \draw[gray,dashed,trace={etale(\g,\i,4)}] plot[domain=0:1,samples=30] ({\X+\W*\x},{4*\H*\x*(1-\x)});
  \draw[orange,line width=5pt,opacity={etale(\g,\i,4)},devient={(\A,-1.1) -- ({\A+\H-.05},-1.1):\u}] ({\X+\W/2},0) -- ({\X+\W/2},\H);
}
\draw[opacity=\r] (0,-1.35) -- (5.2,-1.35);
\foreach \x/\t in {0/0,2.6/1,5.2/2} { \draw[opacity=\r] (\x,-1.27) -- (\x,-1.43); \node[below,opacity=\r] at (\x,-1.4) {$\t$}; }
\draw[blue,line width=5pt,opacity={.35*\m}] (4.875,-1.1) -- (5.2,-1.1);
\draw[blue,very thick,opacity=\k] (5.2,-1.45) -- (5.2,-.8);
```

**Piège : mal compter les termes.** On compte sous les yeux de l'élève.

<!-- figure : compter -->
```tikz
%! vue -0.6:6.6 -1.1:1.1
%! description {Cinq points nommés u0 à u4, numérotés de 1 à 5}
% etape {La somme va de $u_0$ à $u_4{.}$} : a=1 1.4s
% etape {On compte les termes un par un.} : n=1 2s
% bilan {De $u_0$ à $u_n$, il y a \bleu{$n+1$} termes.} : k=1 0.8s
\draw[gray,trace=\a] (0,0) -- (6,0);
\foreach \i in {0,...,4} {
  \fill[opacity={etale(\a,\i,5)}] ({1.5*\i},0) circle (2.6pt);
  \node[above=4pt,opacity={etale(\a,\i,5)}] at ({1.5*\i},0) {$u_\i$};
  \pgfmathtruncatemacro{\j}{\i+1}
  \node[blue,draw,circle,inner sep=2.5pt,opacity={etale(\n,\i,5)},pulse=\k*(\i==4)] at ({1.5*\i},-.65) {$\j$};
}
```

### 7.5 Banque d'images par chapitre

Chercher ici avant d'inventer. Les liens mènent à des figures déjà publiées, à prendre comme modèles.

| Chapitre | Résultat | Idée d'exercice | Piège |
|---|---|---|---|
| **Continuité** | la courbe ne peut pas sauter la hauteur $k$ : [valeur_intermediaire](../../public/data/2eme-bac-sc-ex/continuite/figures/valeur_intermediaire.tikz) | strictement monotone, elle coupe une seule fois ; puis [moitiés](../../public/data/2eme-bac-sc-ex/continuite/figures/moities.tikz) | la partie entière [saute](../../public/data/2eme-bac-sc-ex/continuite/figures/partie_entiere.tikz) par-dessus $k$ |
| **Dérivation** | la corde glisse et devient tangente : [accroissements](../../public/data/2eme-bac-sc-math/derivation-etude/figures/accroissements.tikz) | l'extremum se lit sur le problème : [boîte](../../public/data/2eme-bac-sc-ex/derivation-etude-fonctions/figures/boite.tikz) | $x^3$ : tangente horizontale sans extremum |
| **Suites** | croissante sous un plafond, elle se tasse | l'escalier entre la courbe et $y=x$ : `\escalier` | $(-1)^n$ est bornée et ne converge pas |
| **Primitives** | des courbes décalées vers le haut : [famille](../../public/data/2eme-bac-sc-ex/equations-diff/figures/famille.tikz) | la condition $F(a)=b$ choisit une seule courbe | la constante oubliée |
| **Logarithme** | $\ln(ab)$ : deux aires sous $\frac1x$ mises bout à bout | la somme des $\frac1k$ : figure `harmonique` ci-dessus | $\ln(a+b)$ comparé à $\ln a+\ln b$ sur l'axe |
| **Exponentielle** | en chaque point, la pente vaut la hauteur : [pente0](../../public/data/2eme-bac-sc-ex/exponentielles/figures/pente0.tikz) | même temps pour chaque doublement | $\ln$ et $\exp$ : le [miroir](../../public/data/2eme-bac-sc-ex/exponentielles/figures/miroir.tikz), pas l'inverse |
| **Équations différentielles** | toutes les solutions d'un coup : [famille](../../public/data/2eme-bac-sc-ex/equations-diff/figures/famille.tikz) | un café qui refroidit vers $20$ °C | la condition initiale s'applique à la solution complète |
| **Calcul intégral** | des rectangles de plus en plus fins : `\rectangles` | l'aire [entre](../../public/data/2eme-bac-sc-ex/calcul-integral/figures/entre.tikz) deux courbes | sous l'axe, l'intégrale est négative : [signe](../../public/data/2eme-bac-sc-ex/calcul-integral/figures/signe.tikz) |
| **Nombres complexes** | multiplier par $i$, c'est faire un [quart](../../public/data/2eme-bac-sc-ex/complexes/figures/quart.tikz) de tour | $\lvert z-a\rvert=\lvert z-b\rvert$ : la [médiatrice](../../public/data/2eme-bac-sc-ex/complexes/figures/mediatrice.tikz) | $\tan\theta$ seul ne donne pas le bon quadrant |
| **Géométrie dans l'espace** | la distance suit la normale : [aplomb](../../public/data/2eme-bac-sc-ex/geometrie-analytique-espace/figures/aplomb.tikz) | plan et sphère : le rayon de la [coupe](../../public/data/2eme-bac-sc-ex/geometrie-analytique-espace/figures/coupe.tikz) | deux droites sans point commun ne sont pas toujours parallèles |
| **Probabilités** | [Le gardien](../../public/data/2eme-bac-sc-ex/probabilites/figures/gardien.tikz) réunit deux chemins sur une grille | [La classe](../../public/data/2eme-bac-sc-ex/probabilites/figures/classe.tikz) fait varier le groupe de référence | $P_A(B)$ et $P_B(A)$ sur la même figure |
| **Arithmétique** | l'algorithme d'[Euclide](../../public/data/2eme-bac-sc-math/arithmetique/figures/euclide.tikz) range des carrés | le dernier chiffre d'une puissance tourne : [cycle](../../public/data/2eme-bac-sc-math/arithmetique/figures/cycle.tikz) | simplifier modulo $n$ par un nombre non inversible |
| **Structures algébriques** | une loi est une [table](../../public/data/2eme-bac-sc-math/structures-algebriques/figures/table.tikz) | un [morphisme](../../public/data/2eme-bac-sc-math/structures-algebriques/figures/morphisme.tikz) transporte la table | une table symétrique au début, mais pas partout : la loi n'est pas commutative |
| **Espaces vectoriels** | une base dessine un quadrillage penché | les coordonnées se lisent en suivant ses lignes | deux vecteurs colinéaires n'atteignent qu'une droite |
| **Collège, tronc commun** | `\balance`, `\bande`, `\pente`, `\trianglerectangle` | `\antecedents`, `\tableausignes` | $(a+b)^2$ : les deux rectangles oubliés, `\modeleaire` |

### 7.6 Contrôle d'une figure

- Une seule idée, deux à quatre étapes et un bilan, une phrase de 14 mots au plus.
- Le noir est donné, le bleu est à regarder, l'orange est le second objet dont on parle.
- La dernière image, imprimée, suffit à rappeler l'idée.
- Les valeurs du dessin sont **exactes** : une tangente touche vraiment, une aire a vraiment sa taille.
- `alt` décrit la scène en une phrase ; `aspect` est la largeur divisée par la hauteur de `%! vue`.
- Le bilan ne donne pas la réponse d'un trou placé plus bas.

Puis **la regarder**, étape par étape, à 390 px de large : [le script est prêt](../ARCHITECTURE.md) (section « Voir ce qu'on a fait »). Les
tests prouvent qu'une figure se dessine, jamais qu'elle est claire ni qu'elle est vraie.

### 7.7 Pièges du moteur

| Ce qu'on voit | La cause | Que faire |
|---|---|---|
| rien ne bouge à la première étape | dans la première étape, ce qui précède le premier `\|` est **l'état de départ**, pas un mouvement | `% etape {…} : a=0 \| a=1 1.2s` |
| un objet est là trop tôt | sa variable n'est pas écrite avant son étape | une variable absente du départ vaut `0` : la lui faire garder jusqu'à son tour |
| « Commande LaTeX inconnue : `\rouge` » | seuls `\bleu`, `\orange`, `\viol` et `\vrai` colorent un mot | prendre l'une des quatre |
| « Commande LaTeX inconnue : `\ifdim` » | un texte n'a pas de condition | deux `\node` au même endroit, avec `opacity={\a>0}` et `opacity={\a<=0}` |
| un nombre avec dix décimales | la variable est écrite telle quelle | `\num[precision=1]{\x}` |
| des points et des textes énormes | `%! vue` est plus petite que 4 unités de large | agrandir le dessin : une unité de plus, ou `x=2cm` |
| une étiquette coupée au bord | elle touche la limite de `%! vue` | garder au moins `0.5` de marge de chaque côté |
| la page saute à l'arrivée du dessin | `recit` ou `aspect` manque dans la fiche | `"recit": true` et `aspect` = largeur ÷ hauteur de `%! vue` |
| « figure trop chargée » dans les tests | plus de 80 tracés, 5 étapes, 6 mouvements par étape ou 16 mots par phrase | retirer ce qui ne sert pas l'idée, ou faire deux figures ; ne pas relever la limite |
| la réponse d'un trou se lit sur la figure | la figure est placée avant le trou | placer le trou avant, ou le changer de mot |

**Porte de sortie.** Chaque résultat vedette a son image, au moins deux exercices ont la leur, et aucune figure ne décore.

---

## 8. Étape 6 : choisir et corriger les exercices

**But.** Peu d'exercices, mais **typiques** : ceux que l'élève retrouvera au contrôle et au baccalauréat.

### 8.1 La bonne sélection

| Rôle | Ce qu'il apprend | Exemple |
|---|---|---|
| **Direct** | utiliser la formule une fois | calculer une somme de dix termes |
| **Type** | enchaîner la méthode du chapitre | étudier $u_{n+1}=f(u_n)$ |
| **À l'envers** | partir de la réponse | trouver $n$ pour que la somme dépasse $1{,}99$ |
| **Situation** | modéliser, avec de vrais ordres de grandeur | dose d'un médicament, placement, rebond |
| **Choix** | décider de l'outil | trois limites, trois méthodes |

Un exercice par rôle vaut mieux que cinq exercices du premier type.

### 8.2 Écrire l'idée avant la correction

Au-dessus de chaque exercice, dans le brouillon, une phrase : *« L'idée est de… »*. Si elle manque, l'élève
ne la trouvera pas non plus. Elle devient, selon le cas :

- le **titre de la première étape** (« Lire chaque terme comme une aire ») ;
- une **figure d'exercice**, quand l'idée se voit ;
- la phrase arabe du champ `but`, qui dit le chemin dans la langue de l'élève.

### 8.3 Découper la correction

1. **Une étape, une décision** : choisir l'outil, traduire, calculer, conclure.
2. **Deux à cinq étapes.** Un titre à l'infinitif, de deux à cinq mots.
3. **La première phrase dit ce qu'on fait et pourquoi**, avant le calcul.
4. **Rien de caché** : ni « on montre facilement », ni « évidemment ».
5. **La dernière étape répond à la question posée**, avec une phrase, une unité, un ordre de grandeur.
6. **Une vérification** quand elle tient en une ligne.

Lire seulement les titres des étapes : ils doivent former un plan que l'élève peut réciter.

### 8.4 Où mettre les trous

| Mettre un trou sur… | Ne pas mettre de trou sur… |
|---|---|
| l'hypothèse qu'on oublie | un mot de liaison |
| le choix de l'outil | une donnée de l'énoncé |
| le nombre de termes, la borne, le signe | un calcul que personne ne rate |
| la conclusion | une réponse écrite à la ligne suivante |

**Le double relu** : lire le passage avec un blanc à la place du trou. Si la réponse se lit ailleurs, déplacer le trou.
`check-revision.mjs` signale ces cas.

**Porte de sortie.** Chaque attendu « savoir faire » a son exercice. Chaque résultat numérique a été recalculé par programme.

---

## 9. Étape 7 : rédiger

**But.** Une langue simple, exacte, que l'élève comprend à la première lecture.

### 9.1 Les règles

1. **Une phrase, une idée**, vingt mots au plus.
2. **Le sujet d'abord** : « La fonction $f$ est croissante », pas « On peut remarquer qu'il en résulte que… ».
3. **Le même mot pour la même chose**, du début à la fin.
4. **Le mot du manuel marocain** : « dresser le tableau de variations », « en déduire », « déterminer ».
5. **Chaque paragraphe se comprend sans son titre** : il ne commence ni par « Cette », ni par « Il ».
6. **Une phrase annonce chaque formule** ; une phrase dit ce qu'elle apporte.
7. **On parle de l'action** : « on divise par $x^2$ », pas « il convient de procéder à une division ».
8. **On dit ce qui est faux** aussi clairement que ce qui est vrai.

### 9.2 Avant et après

| Avant | Après |
|---|---|
| Il est important de noter que la réciproque de ce théorème n'est pas toujours vraie. | La réciproque est fausse : $\lvert x\rvert$ est continue en $0$, mais n'y est pas dérivable. |
| En vertu de la continuité de $f$ sur l'intervalle considéré, on obtient le résultat souhaité. | $f$ est continue sur $[0\,;1]$ et $f(0)\,f(1)<0$. Donc $f(x)=0$ a une solution. |
| Le calcul de la limite s'effectue aisément. | On factorise par $n^2$ : la limite est $3$. |
| Cette formule permet de calculer des sommes. | Elle donne un total : distance, capital, population. |

### 9.3 Notations

| On écrit | On n'écrit pas |
|---|---|
| `$0{,}5$` | `$0.5$` |
| `$[a\\,;b]$`, `$]a\\,;b[$` | `$(a,b)$` pour un intervalle ouvert |
| `$\\displaystyle\\lim_{x\\to a}f(x)$` | `$\\lim f$`, ou une limite écrite avec une flèche seule |
| `\\overrightarrow{AB}` | `\\vec{AB}` |
| « environ $12{,}6$ m » | un résultat physique avec huit décimales |

Dans le JSON, chaque `\` est doublé. Dans un fichier `.tikz`, il est simple.

### 9.4 L'arabe

- `titleAr` : le terme du manuel marocain, court, à côté du titre français.
- `but` : une phrase d'action, qui dit l'idée de l'exercice.
- `lexique` : les mots du chapitre que l'élève ne connaît pas en français. On traduit une expression entière, jamais mot à mot.
- `\\mot{montrer}{Montrer que}` : la consigne traduite au toucher. Les clés sont dans [consignes.json](../../public/data/consignes.json).
- Un terme dont on n'est pas sûr se note « à valider par un enseignant » dans le compte rendu.

### 9.5 Trois relectures

1. **L'élève.** Lire à voix haute. Toute phrase relue deux fois est réécrite.
2. **Le professeur.** Chaque hypothèse, chaque quantificateur, chaque intervalle. Que dirait un inspecteur ?
3. **Le correcteur.** Chercher l'erreur : signe, borne, unité, réponse d'un trou.

**Porte de sortie.** Aucune formule vide, aucune phrase de plus de vingt mots, aucun mot étranger au programme.

---

## 10. Étape 8 : assembler, contrôler, livrer

### 10.1 Où vont les fichiers

```text
public/data/<classe>/<chapitre>/
  revisions/fiche_<chapitre>_express.json   la fiche
  figures/<id>.tikz                         une figure par fichier
  manifest.json                             « revisions » et « figures » la déclarent
```

Dans la fiche, une figure racontée s'appelle ainsi :

```json
{ "t": "figure", "kind": "tikz", "ref": "decalage", "recit": true, "aspect": 2.516,
  "legend": "Que reste-t-il de $S-qS$ ?", "alt": "Deux rangées de cases décalées ; les cases communes s’éliminent" }
```

**Les noms durent.** Un trou a un nom unique (`\\blank[s1]{…}`), un bloc a un `rang`. Quand on améliore une fiche en ligne, on
garde ceux qui existent ; un bloc nouveau prend un rang libre (101, 102…).

### 10.2 Les contrôles, dans l'ordre

La fiche seule, en une seconde :

```bash
node scripts/check-revision.mjs public/data/<classe>/<chapitre>/revisions/<fiche>.json
```

Pour une fiche déjà en ligne, la comparer à l'ancienne : aucune réponse d'élève ne doit se perdre.

```bash
node scripts/check-revision.mjs <nouvelle.json> --avant <ancienne.json>
```

Les listes, les pages imprimables et les fichiers construits :

```bash
node scripts/manifests.mjs
```

```bash
npm run build:fiches && npm run build && node scripts/rewards-meta.mjs
```

Tout le projet :

```bash
npm test
```

```bash
npm run audit
```

Enfin, **ouvrir la fiche** (`npm run dev`) sur téléphone et sur ordinateur, en français et en arabe. Jouer chaque figure
jusqu'au bilan, ouvrir chaque solution, toucher chaque « Revoir ».

| Message du contrôle | Que faire |
|---|---|
| `✗` | à corriger, sans exception |
| `!` phrase longue, réponse visible, formule vide | à corriger presque toujours |
| `!` paragraphe sans image ou sans exercice | à justifier : une définition courte peut s'en passer |

### 10.3 Le compte rendu

```text
Fiche : <classe>, <chapitre> · note : <n>/100
Mesures : <ligne « tableau de bord » du contrôle>

Corrigé dans l'exemplaire : <ancienne valeur → bonne valeur, et pourquoi>
Ajouté : <attendus, figures, exercices qui n'étaient pas dans l'exemplaire>
Retiré : <quoi, et pourquoi>
Figures : <une ligne par figure : l'idée qu'elle montre>
À valider par un enseignant : <termes arabes, choix de programme>
Non vérifié : <ce qui n'a pas pu l'être>
```

---

## 11. Exemple complet, avant et après

### 11.1 L'exemplaire

Un extrait écrit pour ce guide, avec des défauts courants :

> **Comment calculer la somme ?**
> La somme des termes d'une suite géométrique est $S=u_0\dfrac{1-q^n}{1-q}$. Il est important de noter que cette
> formule est très utile.
> *Exemple.* Une balle rebondit : elle monte à 1 m puis de moitié à chaque fois. Hauteur totale ?
> *Solution.* $S=\dfrac{1-(1/2)^n}{1-1/2}\to2$.

### 11.2 Le diagnostic

| Constat | Verdict | Décision |
|---|---|---|
| De $u_0$ à $u_n$, l'exposant est $n+1$, pas $n$ | corriger | formule avec le **nombre de termes** |
| $q\neq1$ absent | corriger | le premier trou porte dessus |
| Titre en question | réécrire | « Somme de termes d'une suite géométrique » |
| « Il est important de noter… » | couper | |
| La balle : bon exemple, énoncé flou | réécrire | trois questions, $h_n$ défini |
| Correction en un bloc, limite avec une flèche | réécrire | trois étapes, `\lim` complet |
| Aucune image | ajouter | `decalage` (résultat), `rebonds` (exercice), `compter` (piège) |

### 11.3 La fiche obtenue

Elle est valide : `npm test` la relit avec `check-revision.mjs`. Les figures sont celles de la partie 7.4.

<!-- fiche : somme-geometrique -->
```json
{
  "format": "express",
  "version": 1,
  "header": {
    "title": "Somme géométrique",
    "titleAr": "مجموع هندسي",
    "subtitle": "Révision express",
    "subtitleAr": "مراجعة سريعة",
    "context": "Exemple du guide"
  },
  "accueil": {
    "intro": [
      "Une balle remonte à $1$ m, puis chaque rebond monte moitié moins haut. Imaginons qu’elle rebondisse sans fin.",
      "En ajoutant toutes ces hauteurs, obtient-on un total infini ?"
    ]
  },
  "sections": [
    {
      "id": "a",
      "court": "Somme géométrique",
      "title": "Somme de termes d’une suite géométrique",
      "titleAr": "مجموع حدود متتابعة لمتتالية هندسية",
      "blocks": [
        {
          "type": "idee",
          "rang": 1,
          "body": [
            "On veut additionner $1+q+q^2+q^3$ sans calculer chaque puissance. On appelle $S$ cette somme, et on la compare à $qS$.",
            { "t": "figure", "kind": "tikz", "ref": "decalage", "recit": true, "aspect": 2.516, "legend": "Que reste-t-il de $S-qS$ ?", "alt": "Deux rangées de cases décalées ; les cases communes s’éliminent" }
          ]
        },
        {
          "type": "idee",
          "title": "Formule de la somme",
          "rang": 2,
          "body": [
            "Soit une suite géométrique de raison $q\\neq\\blank[s1]{1}$. La somme de $N$ termes qui se suivent est :",
            { "t": "eq", "text": "$S=\\text{premier terme}\\times\\dfrac{1-\\blank[s2]{q^{N}}}{1-q}$", "encadre": true },
            "Si $q=1$, tous les termes sont égaux : la somme vaut $N$ fois le premier."
          ]
        },
        {
          "type": "cadre",
          "title": "Attention",
          "rang": 3,
          "body": [
            "$N$ compte les termes, il ne se lit pas toujours sur le dernier indice.",
            { "t": "figure", "kind": "tikz", "ref": "compter", "recit": true, "aspect": 3.273, "legend": "Combien de termes de $u_0$ à $u_4$ ?", "alt": "Cinq points nommés u0 à u4, numérotés de 1 à 5" },
            "De $u_1$ à $u_n$, il y a \\blank[s3]{$n$} termes. De $u_3$ à $u_{10}$, il y en a \\blank[s4]{$8$}."
          ]
        },
        {
          "type": "application",
          "rang": 4,
          "enonce": [
            "Une balle remonte à $1$ m, puis chaque rebond monte moitié moins haut. On note $h_n$ la hauteur du rebond numéro $n$, en mètres, avec $h_1=1$.",
            { "t": "ol", "items": [
              "\\mot{montrer}{Montrer que} $h_n=\\left(\\dfrac12\\right)^{n-1}$.",
              "\\mot{calculer}{Calculer} $S_n=h_1+h_2+\\dots+h_n$ en fonction de $n$.",
              "\\mot{determiner}{Déterminer} la limite de $S_n$. Que dit-elle de la balle ?"
            ] }
          ],
          "but": "نجمع ارتفاعات الارتدادات بصيغة مجموع متتالية هندسية، ثم نحسب النهاية.",
          "etapes": [
            {
              "q": 1,
              "titre": "Reconnaître la suite",
              "body": [ "Chaque hauteur est la précédente multipliée par $\\blank[s5]{\\dfrac12}$. La suite $(h_n)$ est donc géométrique, de premier terme $h_1=1$, et $h_n=1\\times\\left(\\dfrac12\\right)^{n-1}$." ]
            },
            {
              "q": 2,
              "titre": "Compter, puis appliquer",
              "body": [
                "De $h_1$ à $h_n$, il y a \\blank[s6]{$n$} termes. La formule donne :",
                { "t": "calc", "rows": [
                  ["", "S_n", "=", "1\\times\\dfrac{1-\\left(\\frac12\\right)^n}{1-\\frac12}"],
                  ["", "", "=", "2\\left(1-\\left(\\dfrac12\\right)^n\\right)"]
                ] }
              ]
            },
            {
              "q": 3,
              "titre": "Passer à la limite",
              "body": [
                "Comme $-1\\lt\\dfrac12\\lt1$, on a $\\displaystyle\\lim_{n\\to+\\infty}\\left(\\dfrac12\\right)^n=\\blank[s7]{0}$.",
                { "t": "resultat", "parts": ["$\\displaystyle\\lim_{n\\to+\\infty}S_n=2$"] },
                "La balle rebondit sans fin, mais le total de ses remontées ne dépasse pas $2$ m.",
                { "t": "figure", "kind": "tikz", "ref": "rebonds", "recit": true, "aspect": 1.376, "legend": "Pourquoi le total reste-t-il sous $2$ m ?", "alt": "Les hauteurs des rebonds, posées bout à bout, s’approchent de 2 mètres" }
              ]
            }
          ]
        }
      ],
      "bilan": [
        "Je sais retrouver la formule de la somme en calculant $S-qS$. \\voir{a}",
        "Je sais compter les termes d’une somme. \\voir{a}",
        "Je sais calculer une somme de termes d’une suite géométrique. \\voir{a}",
        "Je sais dire si un total grandit sans fin ou s’approche d’un nombre. \\voir{a}"
      ]
    }
  ]
}
```

---

## 12. Grille de notation

Le robot note sa propre fiche avant de livrer, avec une preuve par ligne. Sous 85, il recommence l'étape la plus faible.

| Critère | Points | Plein si… |
|---|:-:|---|
| **Exactitude** | 25 | tout est recalculé ; hypothèses et réciproques sont justes ; les dessins sont exacts |
| **Programme** | 15 | chaque attendu a son paragraphe et son exercice ; rien d'étranger n'est caché |
| **Images** | 20 | chaque résultat vedette et deux exercices ont une figure qui passe le test muet |
| **Exercices** | 15 | les cinq rôles sont là ; l'idée est dite ; les corrections sont découpées |
| **Langue** | 15 | aucune phrase à relire ; un mot par notion ; l'arabe est celui du manuel |
| **Mémoire** | 10 | les trous portent sur le décisif ; « Je sais… » couvre les attendus ; l'aide diminue |

**Éliminatoire**, quelle que soit la note : un résultat faux, un attendu absent, une réponse d'élève perdue, un contenu
recopié d'un manuel, une erreur `✗` du contrôle.

Une bonne note dit que la fiche est bien faite. Elle ne dit pas que les élèves apprennent. Pour le savoir, comparer
après quelques jours leurs réponses au quiz, leur certitude et leurs phrases « Je sais… », puis reprendre la partie qui échoue.

---

## 13. Consigne prête à copier

```text
Refais la révision express d'un chapitre.

Classe : <2eme-bac-sc-ex, 2eme-bac-sc-math, …>
Chapitre : <nom et dossier>
Exemplaire : <chemin de la fiche, du PDF, ou texte collé>
Programme : <carte de la classe dans doc/programme/, ou texte officiel>

Lis en entier doc/guides/GUIDE_REVISION_EXPRESS_V2.md, puis FORMAT_EXPRESS.md et les parties 3, 7 et 10
d'Atelier.md. Suis les huit étapes dans l'ordre et respecte chaque porte de sortie.

Avant d'écrire la fiche, montre-moi en une page :
1. le diagnostic de l'exemplaire (garder, corriger, réécrire, couper, ajouter) ;
2. la carte des 5 à 9 idées, avec l'image de chacune ;
3. le plan : titres « A. », exercices, figures.

Ensuite, sans me redemander :
- écris la fiche et les figures ; refais chaque calcul par programme ;
- garde les noms des trous, les rangs et l'ordre des « Je sais… » si la fiche est en ligne ;
- lance les contrôles de la partie 10, puis ouvre la fiche sur téléphone et sur ordinateur ;
- note-la avec la grille de la partie 12 et corrige jusqu'à 85 au moins ;
- rends le compte rendu de la partie 10.3, avec ce que tu n'as pas pu vérifier.

N'invente ni attendu, ni donnée présentée comme venant de l'exemplaire. Ne recopie aucun manuel.
```

---

## 14. Sources

**Apprentissage**
- Dunlosky, Rawson, Marsh, Nathan, Willingham (2013). *Improving Students' Learning With Effective Learning Techniques*. [doi.org/10.1177/1529100612453266](https://doi.org/10.1177/1529100612453266)
- Roediger, Karpicke (2006). *Test-Enhanced Learning*. Psychological Science. [Notice PubMed](https://pubmed.ncbi.nlm.nih.gov/16507066/) ; chiffres de l'expérience 2 : [université Washington](https://source.washu.edu/2006/03/repeated-testtaking-better-for-retention-than-repeated-studying/)
- Rohrer, Dedrick, Hartwig, Cheung (2020). Essai sur 54 classes. Journal of Educational Psychology, 112(1). [Résumé de l'IES](https://ies.ed.gov/use-work/awards/efficacy-study-interleaved-mathematics-practice)
- Sinha, Kapur (2021). *When Problem Solving Followed by Instruction Works*. [doi.org/10.3102/00346543211019105](https://doi.org/10.3102/00346543211019105)
- Fyfe, McNeil, Son, Goldstone (2014). *Concreteness Fading in Mathematics and Science Instruction*. [doi.org/10.1007/s10648-014-9249-3](https://doi.org/10.1007/s10648-014-9249-3)
- Barbieri, Booth (2016), sur les exemples incorrects en algèbre ; Renkl et Atkinson, sur les exemples corrigés dont l'aide diminue.
- Pashler, McDaniel, Rohrer, Bjork (2008). *Learning Styles: Concepts and Evidence*. [Notice PubMed](https://pubmed.ncbi.nlm.nih.gov/26162104/)
- Dehaene (2018). *Apprendre !*, Odile Jacob. Les quatre piliers : [document de l'académie de Lyon](https://meyzieu-decines.circo.ac-lyon.fr/spip/IMG/pdf/les_quatre_piliers_de_l_apprentissage_stanislas_dehaene.pdf)

**Images et animations**
- Mayer, principes de l'apprentissage multimédia. [Synthèse de l'auteur](https://www.unh.edu/teaching-learning-resource-hub/sites/default/files/media/2023-06/itow-research-based-principles-for-designing-multimedia-instruction-mayer.pdf)
- Tversky, Morrison, Bétrancourt (2002). *Animation: can it facilitate?* [Article](https://hci.stanford.edu/courses/cs448b/papers/Tversky_AnimationFacilitate_IJHCS02.pdf)
- Berney, Bétrancourt (2016). *Does animation enhance learning? A meta-analysis*. [doi.org/10.1016/j.compedu.2016.06.005](https://doi.org/10.1016/j.compedu.2016.06.005) ; effet moyen et analyse de 2020 rapportés par [Ploetzner, Berney, Bétrancourt (2021)](https://link.springer.com/article/10.1007/s11251-021-09541-w)

**Didactique des mathématiques**
- Brousseau, théorie des situations. [Glossaire](https://sites.unipa.it/grim/Gloss_fr_Brousseau.pdf)
- Duval, registres de représentation. [Article](https://mathinfo.unistra.fr/websites/math-info/irem/Publications/Annales_didactique/vol_13/adsc13-2008_004.pdf)
- Douady, jeux de cadres et dialectique outil-objet. [Article de 1987](https://numdam.org/item/PSMIR_1987___5_A1_0/)
- Vergnaud, champs conceptuels ; Chevallard, praxéologies ; Bachelard, obstacles.

**Plateformes et éditeurs**
- [Niveaux de maîtrise de Khan Academy](https://support.khanacademy.org/hc/en-us/articles/5548760867853) · [Comment Brilliant enseigne](https://brilliant.org/resources/choosing-brilliant/how-brilliant-teaches-math/) · [3Blue1Brown](https://www.3blue1brown.com/faq/) · [SchoolMouv](https://www.schoolmouv.fr/mathematiques) · [Structure d'un manuel Sésamath](https://ctan.ceremade.dauphine.fr/macros/latex/contrib/sesamanuel/sesamath-doc-fr.pdf) · [Hyperbole, Nathan](https://hyperbole.nathan.fr/terminale-specialite-2020/assets/list)

La plupart de ces travaux ont été lus en résumé ou en synthèse, non en entier. Avant de citer un chiffre ailleurs, ouvrir
l'article. Aucun ne porte sur nos fiches : l'effet sur nos élèves reste à mesurer.
