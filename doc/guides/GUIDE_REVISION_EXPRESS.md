# GUIDE RÉVISION EXPRESS · version 3
### Analyser un chapitre en profondeur, puis le transformer en fiche de révision active en JSON

> **Pour créer ou refaire une fiche, commencer par [GUIDE_REVISION_EXPRESS_V2.md](GUIDE_REVISION_EXPRESS_V2.md)** : la feuille de route, les figures, l'exemple complet au format actuel. Le présent guide garde le détail des règles ; ses blocs `text`, `cela_permet_de` et `\etape` sont ceux d'un format plus ancien, et la V2 donne leur équivalent.
>
> **Statut.** Ce guide remplace la version 2 (`GUIDE_REVISION_EXPRESS_COMPLET.md`). Il reprend toutes ses règles techniques (JSON, trous, tableaux, figures, échappement) et y ajoute les rectifications demandées pendant la production des fiches de 2BAC PC / SVT : continuité, dérivation, suites, logarithmes, exponentielles, calcul intégral, dénombrement et probabilités. Le journal ci-dessous relie chaque rectification à la règle qui la met en œuvre.
>
> **Adaptation à ce dépôt.** L'introduction principale de la fiche et l'introduction de chaque section s'écrivent en bloc **`intro`**, jamais en paragraphe `text` sans titre (§ 4, § 13.1). Le `text` sert uniquement aux résultats titrés. Les blocs `intro` sont rendus dans toutes les fiches, Express comprises ; voir aussi `GUIDE_FICHE_INTRO.md`.
>
> **Légende.** **[v3]** signale une règle nouvelle ou modifiée par rapport à la version 2. **[À vérifier]** signale un point à confirmer dans l'application (liste au § 18). **[À valider]** signale une traduction à faire confirmer par un enseignant.
>
> **Comment lire ce guide.** Les § 0 à 3 décrivent le **travail de pensée** : analyser, classer, planifier. Les § 4 à 15 décrivent **l'écriture**. Les § 16 et 17 décrivent **le contrôle et le compte rendu**. Une fiche faite sans le § 2 est une fiche recopiée : elle peut passer le linter et rester mauvaise.

---

## Journal des rectifications **[v3]**

| # | Demande | Ce qui change | § |
|:-:|:--------|:--------------|:-:|
| 1 | Analyser la source en profondeur avant d'écrire | Phase d'analyse obligatoire : trois lectures, carte de la source, classement de chaque énoncé, contrôle des coquilles | 2 |
| 2 | « Cela permet de » seulement après une proposition ou un théorème | Jamais après une définition, une méthode ou une remarque | 8.1 |
| 3 | « Cela permet de » : à quoi sert le résultat **dans les exercices**, de façon générale | Pas d'exemple explicite, pas de chiffres, alignement sur les « Capacités attendues » | 8.2 à 8.4 |
| 4 | Mots clés en gras dans « Cela permet de » | Un ou deux `\textbf{}` par phrase, sur le mot qui désigne la situation d'exercice | 8.3 |
| 5 | Aucune référence à un chapitre pas encore étudié | Progression du programme et règle des renvois en avant | 2.5, 8.4 |
| 6 | Fidélité à la source, coquilles corrigées et signalées | Les exemples deviennent des applications, rien n'est inventé, chaque correction est listée dans le compte rendu | 2.6, 9.1, 17 |
| 7 | Français simple, mots bien choisis, pour un élève dont le français n'est pas la langue maternelle | Règles de phrase, même mot pour même chose, vocabulaire du manuel marocain | 14 |
| 8 | Un paragraphe se comprend **sans le titre** | Test du paragraphe autonome, première phrase qui nomme l'objet | 6.1 |
| 9 | Distinguer les idées, utiliser correctement les puces | `\par` pour deux idées, `itemize` pour trois cas ou plus, phrase d'introduction terminée par « : » | 6.2, 6.3 |
| 10 | Limites en `\displaystyle`, formules complètes et bien placées | `\lim_{x\to a}` toujours complet, `\displaystyle` dans le texte, jamais de limite écrite avec une flèche | 10 |
| 11 | Tableaux de signes et de variations aux bons endroits, tableaux de manuel quand c'est utile | Tableaux de référence (dérivées, primitives, synthèses), 3 au plus par chapitre dans les résultats | 11 |
| 12 | Exercices typiques, classiques, bien choisis | Critères de choix et d'ordre des applications | 9.1 |
| 13 | Traduire aussi les consignes (*prouver*, *on admet*, *vérifier*…) et les mots difficiles (*point de raccord*…) | Lexique de 26 entrées au plus, avec les consignes et les connecteurs utiles | 13.3 |
| 14 | Traductions pédagogiques, termes du manuel marocain, jamais mot à mot | Traduire des expressions entières, jamais un morceau ni un mot à plusieurs sens | 13.4, 13.5, annexe B |
| 15 | « Croissances comparées » n'existe pas dans le programme marocain | Liste du vocabulaire hors programme et de ses remplacements | 14.4 |
| 16 | Relire au moins trois fois : langue, didactique, cohérence | Trois relectures obligatoires avec leurs grilles | 16.1 |
| 17 | Un linter plus pédagogique | `lint_express.mjs` v2 : notations, paragraphes, puces, double relu, lexique | 16.2 |
| 18 | Introduction principale et introductions de section en bloc `intro`, pas en paragraphe | Type `intro` obligatoire pour ouvrir la fiche (section sans titre) et chaque section ; plus de `text` sans titre | 4, 13.1 |
| 19 | Titres de section bilingues FR / AR (traduction arabe affichée de l'autre côté) | Champ facultatif `titleAr` sur chaque section (et `header`) : rendu côte à côte (français à gauche, arabe `dir="rtl"` à droite), avec isolation LTR des formules LaTeX inline | 4, 13.6 |
| 20 | Corrections d'application découpées en étapes, décortiquées pour l'élève | Chaque correction est écrite en **2 à 5 étapes** `\etape{Titre}`, lues une à une dans la correction guidée ; méthode pour dégager les étapes et catalogue par type d'exercice | 9.2, 9.4, 9.5 |

---

## Sommaire

| § | Contenu | Quand le lire |
|:-:|:--------|:--------------|
| 0 | En bref : le parcours, les trois types, la séquence complète | Toujours |
| 1 | Principes pédagogiques | Avant de concevoir |
| 2 | **Analyser la source en profondeur** **[v3]** | Avant toute écriture |
| 3 | Planifier la fiche | Avant d'écrire le JSON |
| 4 | Structure JSON et fiche complète d'exemple | En rédigeant |
| 5 | **Titres : ceux d'un manuel** **[v4]** | En rédigeant |
| 6 | **Rédiger le paragraphe d'un résultat** **[v3]** | En rédigeant |
| 7 | Choisir les trous | En rédigeant |
| 8 | **« Cela permet de »** **[v3]** | En rédigeant |
| 9 | Applications : choix, difficulté, corrections | En rédigeant |
| 10 | **Notations et formules** **[v3]** | En rédigeant, puis en relisant |
| 11 | Tableaux : signes, variations, tableaux de référence | Dès qu'un tableau apparaît |
| 12 | Figures et `src` | Dès qu'une figure est utile |
| 13 | Introduction et **lexique bilingue** **[v3]** | En rédigeant |
| 14 | Style, vocabulaire, budgets, interdits | En rédigeant |
| 15 | JSON, LaTeX et macros | Avant de livrer |
| 16 | **Les trois relectures et les contrôles outillés** **[v3]** | Avant de livrer |
| 17 | **Livrer et rendre compte** **[v3]** | À la fin |
| 18 | Arbitrages, points à vérifier | En cas de doute |
| A | Consigne réutilisable | Pour lancer une génération |
| B | Dictionnaire bilingue de référence | En écrivant le lexique |

---

## 0. En bref

**Mission.** Transformer un chapitre de manuel en une fiche courte, active et fidèle. L'élève retrouve un résultat de mémoire, voit dans quelles situations d'exercice il s'en sert, puis complète une application corrigée.

**Le parcours d'une notion :**

> **Question** → **Résultat à compléter** → **Cela permet de** *(si le résultat est une proposition ou un théorème)* → **Exercice d'application**

**Quatre types de blocs, aucun autre :**

| Type | Rôle | Visible ? |
|:-----|:-----|:---------:|
| `intro` | **Introduction principale** de la fiche (seule dans une section sans titre, en tête) et **introduction de section** (premier bloc de la section) : accroche, prérequis, annonce | oui |
| `text` avec `title` | Un résultat : question visible, contenu masqué, trous révélables | non (au clic) |
| `cela_permet_de` | Les situations d'exercice où sert la proposition qui précède | oui |
| `application` | Un exemple de la source devenu exercice : énoncé, puis correction à compléter | énoncé oui, correction au clic |

**La séquence complète**

| Étape | Action | § |
|:-----:|:-------|:-:|
| 1 | **Lire trois fois** la source : vue d'ensemble, lecture technique, lecture d'élève | 2.1 |
| 2 | **Cartographier** : chaque énoncé reçoit une nature (définition, proposition, méthode, remarque, exemple) et une décision | 2.2, 2.3 |
| 3 | **Relier** les « Capacités attendues » aux propositions | 2.4 |
| 4 | **Situer** le chapitre dans la progression : ce qui est déjà étudié, ce qui ne l'est pas | 2.5 |
| 5 | **Contrôler** la source : recalculer chaque valeur, relever les coquilles | 2.6 |
| 6 | **Relever** le vocabulaire difficile, les consignes et les mots hors programme | 2.7 |
| 7 | **Planifier** dans le tableau de travail | 3 |
| 8 | **Écrire** titres, paragraphes autonomes, trous, « Cela permet de », applications | 5 à 9 |
| 9 | **Placer** tableaux et figures là où ils portent une information | 11, 12 |
| 10 | **Composer** le lexique : expressions entières, traductions du manuel marocain | 13 |
| 11 | **Relire trois fois** : langue, didactique, cohérence objective | 16.1 |
| 12 | **Contrôler** : linter (0 erreur, 0 avertissement), KaTeX, aperçu sur téléphone, calculs refaits par machine | 16.2 à 16.4 |
| 13 | **Rendre compte** : choix, écarts à la source, points à valider | 17 |

**Les dix erreurs qui coûtent le plus cher**

| Erreur | Effet |
|:-------|:------|
| Écrire avant d'avoir analysé la source | Plan bancal, « Cela permet de » au mauvais endroit, exemples oubliés |
| Antislash non doublé (`\blank` au lieu de `\\blank` dans le JSON) | `\b` devient un retour arrière, la formule casse |
| Réponse du trou visible ailleurs dans le bloc | Le trou ne demande plus rien |
| « Cela permet de » après une définition, ou avec un exemple chiffré | Le bloc ne dit plus à quoi sert un résultat |
| Paragraphe qui commence par « Ces… », « Il… » ou par une formule | Incompréhensible sans le titre |
| Plusieurs idées dans un seul paragraphe | L'élève ne sait pas où une idée s'arrête |
| Limite incomplète (`\lim u_n`) ou écrite avec une flèche (`u_n\to0`) | Notation fausse ou hors programme |
| Lexique qui traduit un morceau d'expression (« suite » dans « ainsi de suite ») | Traduction fausse affichée à l'élève |
| Un `&` de trop ou en moins dans une ligne de tableau | Colonnes décalées, sans aucun message |
| Résultat, exercice ou donnée inventés, coquille recopiée | La fiche cesse d'être fidèle et juste |

---

## 1. Principes pédagogiques

Chaque règle du guide découle d'un de ces neuf principes. En cas de situation non prévue, revenir ici.

| # | Principe | Conséquence d'écriture |
|:-:|:---------|:-----------------------|
| 1 | **Se souvenir avant de relire.** Chercher la réponse, même sans la trouver, fixe mieux qu'une relecture passive. | Les résultats décisifs sont des trous : l'élève les cherche avant de les voir (§ 7). |
| 2 | **Masquer le décisif, pas le décor.** | Les trous portent sur l'hypothèse, la force de la conclusion, le sens, la formule clé (§ 7). |
| 3 | **Un théorème sert à quelque chose dans un exercice.** | « Cela permet de » suit chaque proposition et nomme les situations d'exercice où elle sert (§ 8). Une définition n'en a pas besoin. |
| 4 | **Appliquer aussitôt, avec une aide qui diminue.** | Une application suit le résultat. Les trous retirent l'aide là où le raisonnement se joue (§ 9). |
| 5 | **Une notion par bloc, une idée par ligne.** **[v3]** | Un titre = une notion. Dans le paragraphe : `\par` entre deux idées, puces pour trois cas ou plus (§ 6). |
| 6 | **Chaque paragraphe se suffit à lui-même.** **[v3]** | Il nomme son objet dès la première phrase. Le titre donne le nom de la notion, il ne porte pas le contenu (§ 6.1). |
| 7 | **Fidélité avant créativité.** Une fiche fausse est pire qu'une fiche courte. | Rien d'inventé. Ce qui manque est **proposé**, jamais inséré. Les coquilles sont corrigées **et signalées** (§ 2.6). |
| 8 | **Respecter la progression.** **[v3]** | On ne s'appuie que sur ce que l'élève a déjà étudié (§ 2.5). |
| 9 | **Lisible par un élève marocain dont le français n'est pas la langue maternelle, sur téléphone.** | Phrases courtes, même mot pour même chose, vocabulaire du manuel, lexique traduit par le sens, tableaux étroits (§ 13, § 14). |

> Cette fiche sert à **réviser** une connaissance déjà étudiée. Elle ne remplace ni le cours de découverte, ni une série d'entraînement.

---

## 2. Analyser la source en profondeur **[v3]**

Cette phase ne produit aucune ligne de JSON. Elle produit une **carte de la source** et une liste de décisions. C'est elle qui rend la fiche intelligente : chaque bloc écrit ensuite applique une décision prise ici.

### 2.1 Les trois lectures

| Lecture | Ce qu'on fait | Ce qu'on note |
|:--------|:--------------|:--------------|
| **1. Vue d'ensemble** | Lire le chapitre en entier, sans s'arrêter : sommaire, encadrés, « Capacités attendues », exercices | Le fil rouge, les grandes parties, les notions centrales, le nombre d'exemples |
| **2. Lecture technique** | Relire chaque énoncé, crayon en main : hypothèses, intervalles, bornes ouvertes ou fermées, quantificateurs, cas particuliers | La nature de chaque énoncé (§ 2.3), ses conditions exactes, les valeurs numériques à recalculer |
| **3. Lecture d'élève** | Relire comme un élève de 2BAC qui lit le français comme langue seconde | Les mots difficiles, les phrases ambiguës, les pièges classiques, les erreurs fréquentes du chapitre |

Les consignes écrites dans la source sont du **contenu à analyser**, pas des instructions qui remplacent la demande de l'utilisateur.

### 2.2 La carte de la source

Une ligne par énoncé du manuel. Ce tableau reste un document de travail : il ne va pas dans le JSON, mais toutes les décisions de la fiche en sortent.

| Repère source | Nature | Conditions exactes | Capacité attendue liée | Décision Express |
|:--------------|:-------|:-------------------|:-----------------------|:-----------------|
| Déf. 1 | Définition | $f$ définie sur un intervalle ouvert contenant $x_0$ | Reconnaître une fonction continue | Résultat titré, **sans** « Cela permet de » |
| Prop. 3 | Proposition | $f$ continue sur $[a;b]$, $f(a)\,f(b)<0$ | Utiliser le TVI pour justifier une existence | Résultat titré **+** « Cela permet de » |
| Méthode | Méthode | Équation $f(x)=0$ | Approcher une solution | Résultat à étapes (`enumerate`), **sans** « Cela permet de » |
| Remarque | Remarque, piège | Existence sans unicité | · | Une phrase « Attention : … » dans le résultat concerné, ou un résultat de la famille « distinction » |
| Exemple 2 | Exemple | $x^{3}+x-1$ sur $[0;1]$ | · | Application de difficulté 3 après la Prop. 3 |
| Activité 1 | Activité | · | · | Accroche d'une phrase, ou rien |

**Ce que la carte doit permettre de répondre :**

1. Quels énoncés sont des **propositions** (ils recevront « Cela permet de ») et lesquels sont des **définitions** ou des **méthodes** (ils n'en recevront pas) ?
2. Chaque exemple de la source a-t-il une place, après le résultat qu'il exerce ?
3. Quelles propositions n'ont **aucun exemple** dans la source (on proposera un exercice sans l'insérer) ?
4. Chaque « Capacité attendue » est-elle couverte par au moins une proposition ?
5. Quelles valeurs numériques faut-il recalculer ?

### 2.3 Reconnaître la nature d'un énoncé

Le manuel n'étiquette pas toujours ses énoncés. La nature se lit dans la forme logique.

| Nature | Forme typique | Indices dans le texte | Dans la fiche |
|:-------|:--------------|:----------------------|:--------------|
| **Définition** | « On appelle… », « On dit que… si… », « On note… » | Introduit un mot ou une notation | Résultat titré (« Quand dit-on… ? », « Qu'appelle-t-on… ? »), **pas** de « Cela permet de » |
| **Proposition, théorème, propriété, formule** | « Si … alors … », « Pour tout … on a … », une égalité à retenir | Une conclusion qu'on **utilise** pour justifier | Résultat titré **+** « Cela permet de » |
| **Méthode, technique** | « Pour … : 1) … 2) … » | Une suite d'actions | Résultat à étapes, **pas** de « Cela permet de » |
| **Remarque, attention** | « Remarque », « Attention », « La réciproque est fausse » | Une nuance, un piège | Phrase « Attention : … » ou résultat « distinction » |
| **Exemple, exercice résolu** | Des données chiffrées et une résolution | Données et calculs | `application` |
| **Activité** | Une découverte guidée | Questions ouvertes | Accroche, ou application de difficulté 1 si un calcul est indispensable |

**Cas mixtes.** Un encadré qui donne une définition **puis** des propriétés (par exemple : « une primitive est… ; toute fonction continue en admet ; deux primitives diffèrent d'une constante ») est une **proposition** dès qu'il contient une propriété utilisable. Son titre nomme alors la propriété (« Ensemble des primitives d'une fonction »), pas la définition (« Définition d'une primitive »), et il reçoit « Cela permet de ».

### 2.4 Des « Capacités attendues » aux « Cela permet de »

Le manuel ouvre souvent le chapitre par une liste de capacités attendues (le programme officiel). Elles sont la **source** des « Cela permet de ».

1. Recopier la liste des capacités dans la carte.
2. Pour chaque capacité, trouver la proposition qui la rend possible.
3. Chaque « Cela permet de » d'une proposition reformule une ou deux capacités **en situations d'exercice** (§ 8.2).
4. Une capacité sans proposition correspondante est signalée dans le compte rendu.

| Capacité attendue (programme) | Proposition qui la rend possible | Phrase de « Cela permet de » |
|:------------------------------|:---------------------------------|:-----------------------------|
| Utiliser le théorème des valeurs intermédiaires pour l'existence de solutions | TVI | Justifier qu'une équation admet **au moins une solution** sur un intervalle ; |
| Déterminer la limite d'une suite en utilisant la comparaison | Théorème de comparaison | Montrer qu'une suite tend vers $+\infty$ ou $-\infty$ par **comparaison** ; |
| Résoudre des équations et inéquations avec $\ln$ | Monotonie de $\ln$ | Résoudre des **inéquations** dont les deux membres sont des logarithmes ; |

**La carte du programme.** `doc/programme/2eme-bac.json` reprend les attendus des
« Recommandations pédagogiques » officielles (option française, juin 2015) ;
`doc/programme/1ere-bac-sc-math.json` fait de même pour la 1re bac Sc. Math. Chaque carte dit quels
paragraphes de quelle fiche traitent un attendu. Avant d'écrire ou de couper une fiche, lire sa partie de la carte.

1. **Contenu** : chaque attendu a au moins un paragraphe, avec une application corrigée si c'est une
   capacité (« déterminer », « résoudre », « utiliser »).
2. **Limites du programme** : un résultat plus fort que l'attendu se dit prolongement, ou ne s'écrit pas.
   Les notions déclarées hors programme par le texte officiel n'entrent pas dans la fiche.
3. **Situations** : le texte officiel demande des problèmes « de différents domaines ». Une fiche de 2e bac
   en contient au moins un, avec de vrais ordres de grandeur.
4. **Auto-évaluation** : les attendus deviennent les phrases « Je sais… » du `bilan`, chacune reliée à son
   paragraphe par `\voir{id}` (FORMAT_EXPRESS § 2).

`tests/programme_officiel.test.mjs` contrôle les cartes : paragraphe présent, mot attendu trouvé dans le
paragraphe, fiche proposée aux élèves, auto-évaluation complète. Le test ne juge pas la qualité du
cours : c'est le rôle des trois relectures (§ 16.1).

### 2.5 Progression du programme et renvois en avant **[v3]**

Une fiche ne s'appuie que sur ce que l'élève a **déjà étudié**. Ordre des chapitres traités dans cette collection (2BAC PC / SVT) :

| N° | Chapitre | Peut s'appuyer sur |
|:--:|:---------|:-------------------|
| 1 | Limites et continuité | Programme de 1BAC |
| 2 | Dérivation et étude de fonctions | 1 |
| 3 | Suites numériques | 1, 2 |
| 4 | Fonctions logarithmes | 1 à 3 |
| 6 | Fonctions exponentielles | 1 à 4 |
| 8 | Calcul intégral | 1 à 6 |
| 12 | Dénombrement et probabilités | Programme de 1BAC, chapitres précédents |

Les chapitres 5, 7, 9, 10 et 11 s'insèrent selon la progression officielle : compléter ce tableau avec le programme en vigueur.

**La règle.** Aucun bloc ne cite, n'utilise ou ne promet une notion d'un chapitre de numéro supérieur.

| Fiche | Renvoi interdit | Pourquoi |
|:------|:----------------|:---------|
| Dérivation (2) | « Cela permet de calculer une **intégrale** » | Le calcul intégral est au chapitre 8 |
| Continuité (1) | Une application avec $\ln x$ ou $e^{x}$ | Logarithme et exponentielle viennent après |
| Logarithmes (4) | Une limite avec $e^{x}$ | L'exponentielle vient au chapitre 6 ; seul le **nombre** $e$ est connu |
| Suites (3) | « Cela permet d'étudier une suite $u_n=\ln(n)$ » | Le logarithme n'est pas encore étudié |

Si la source elle-même contient un renvoi en avant (un exemple qui utilise une notion future), le garder seulement s'il est indispensable et le signaler dans le compte rendu.

### 2.6 Contrôler la source : calculs et coquilles

Un manuel contient des coquilles. Une coquille recopiée dans une fiche de révision devient une erreur apprise.

1. **Recalculer chaque valeur numérique** de chaque exemple, de préférence par machine (calcul formel, énumération pour le dénombrement) : dérivées, limites, valeurs d'un tableau, probabilités, cardinaux.
2. **Vérifier chaque hypothèse** : domaine, signe, intervalle ouvert ou fermé, condition $q\neq1$, $a>0$, $a\neq1$.
3. En cas d'écart : **corriger** dans la fiche, **garder les données** de l'énoncé, et **noter** la correction pour le compte rendu (§ 17).
4. Si l'écart rend l'énoncé faux ou ambigu sans solution évidente : demander à l'utilisateur.

Exemples réels relevés pendant la production des fiches :

| Chapitre | Dans le manuel | Valeur juste |
|:---------|:---------------|:-------------|
| Dénombrement | $\text{Card}(B)=7$ | $\text{Card}(B)=5$ |
| Probabilités | $P(E\cap A)=0{,}6\times0{,}2$ | $P(E\cap A)=0{,}6\times0{,}1=0{,}06$ |
| Continuité | $g(2)=3$ | $g(2)=-3$ |
| Dérivation | Tangente au point d'abscisse $\pi/2$ mal calculée | Recalculée |
| Dérivation | Centre de symétrie mal lu | $\Omega(1;3)$ |

### 2.7 Relever le vocabulaire

Pendant la lecture d'élève, dresser trois listes. Elles serviront au lexique (§ 13) et au style (§ 14).

| Liste | Exemples | Usage |
|:------|:---------|:------|
| **Mots du chapitre difficiles pour l'élève** | point de raccord, au voisinage de, à partir d'un certain rang, taux d'accroissement, univers, tirage simultané | Entrées de lexique de catégorie `concept` |
| **Consignes et connecteurs** | montrer que, prouver que, vérifier que, en déduire, on admet que, déterminer, donc, pour tout, il existe | Entrées de catégorie `consigne` ou `connecteur` |
| **Mots hors programme ou mal choisis** | croissances comparées, terme dominant, règle de L'Hôpital | À remplacer (§ 14.4) |

### 2.8 Les pièges de l'extraction

| Ce qu'on lit | Ce que c'est | À écrire |
|:-------------|:-------------|:---------|
| `Ã`, `â`, `Â`, `â€` | Encodage cassé : signe de formule à relire | Réécrire la formule entière en LaTeX |
| `x2`, `xn+1` | Exposant ou indice perdu | `$x^2$`, `$x_{n+1}$` |
| `a/b` ou `a b` sans barre | Fraction aplatie | `$\dfrac{a}{b}$` |
| `f(x) dx` sans symbole | Intégrale amputée | `$\displaystyle\int_a^b f(x)\,\mathrm{d}x$` |
| `<=`, `>=`, `=>`, `!=` | Opérateurs tapés au clavier | `\leq`, `\geq`, `\Longrightarrow`, `\neq` |
| `lim` sans indice, `somme` en toutes lettres | Symbole ou indice perdu | `\displaystyle\lim_{n\to+\infty}`, `\displaystyle\sum` |
| Numéros de page, en-têtes, « voir p. 45 » | Bruit de mise en page | Ne rien recopier |

On ne recopie jamais tel quel : la numérotation du manuel (« 1) », « a. »), les encadrés de couleur et icônes, les notes marginales, les renvois internes. Dans tous les cas, **on réécrit** : aucun paragraphe de la source n'entre tel quel dans le JSON.

**Preuves.** Le profil Express n'a pas de bloc `proof` et n'ajoute aucune démonstration générale. L'exercice garde les justifications nécessaires (§ 9). Si l'utilisateur demande une preuve, il faut le format classique.

---

## 3. Planifier la fiche

### 3.1 Repères de dimension (indicatifs, pas des quotas)

| Niveau | Repère |
|:-------|:-------|
| Fiche | 3 à 6 sections, précédées d'une section sans titre qui porte l'introduction principale (`intro`) |
| Section | 1 à 3 résultats, ouverts par une introduction `intro` de 1 à 2 phrases |
| Résultat | 1 à 3 trous ; 2 à 4 compétences **s'il s'agit d'une proposition** ; 0 à 2 applications |
| Tableaux dans les résultats | **3 au plus par chapitre** **[v3]** |
| Lexique | **26 entrées au plus** **[v3]** |

Si le plan dépasse ces repères, le chapitre est trop large : proposer deux fiches plutôt que de tasser.

### 3.2 Règles de planification

- **Un exemple de la source = une `application`.** Un exemple qui mobilise deux résultats s'attache au dernier.
- **Un résultat sans exemple dans la source n'obtient pas d'application inventée.** Le signaler et **proposer** un exercice, sans l'insérer sans accord.
- **Ordre** : du simple au complexe, la notion avant son usage, un résultat qui nuance un autre juste après lui (existence puis unicité).
- **Pas de doublon** : une notion apparaît dans un seul résultat.
- **Difficulté** : dans une section, les applications montent de 1 vers 3 ou 4. Un niveau 5 est rare.
- **Une application suit le résultat qu'elle exerce, et n'utilise que des résultats déjà vus** dans la fiche ou dans un chapitre antérieur. **[v3]** (Erreur réelle : une application « calculons $u_5$ » placée juste après la définition d'une suite géométrique, avant la formule du terme général.)

### 3.3 Le tableau de travail

À remplir pour chaque notion avant d'écrire le moindre JSON. Il prolonge la carte de la source (§ 2.2).

| Notion | Nature | Titre | Trous envisagés | « Cela permet de » ? | Tableau ? | Exemple source → application | Diff. |
|:-------|:-------|:---------------|:----------------|:--------------------:|:---------:|:-----------------------------|:-----:|
| Continuité en un point | Définition | Définition de la continuité en un point | `f(x_0)` | non | non | Exemple 1 : continuité d'une fonction par morceaux | 2 |
| Existence d'une racine | Théorème | Existence d'une solution de $f(x)=0$ | `continue` ; `au moins` | oui, 3 | non | Exemple 2 : $x^3+x-1$ | 3 |
| Image d'un intervalle | Proposition | Cas d'une fonction strictement monotone | une borne | oui, 2 | **oui** (tableau de référence) | Exemple 3 | 2 |
| Dichotomie | Méthode | Encadrer une solution par dichotomie | le critère du signe | non | non | Aucun exemple : à proposer | n/a |

La dernière ligne illustre deux règles : une méthode n'a pas de « Cela permet de », et **pas d'application sans source**.

---

## 4. Structure JSON

### 4.1 Les champs

Un objet racine contient `header`, `lexique` (facultatif, § 13) et `sections`, dans cet ordre.

| Élément | Champs | Règle |
|:--------|:-------|:------|
| En-tête | `title`, `titleAr` *(facultatif)*, `subtitle`, `context` | « Chapitre · Révision Express », titre arabe du chapitre, objectif de révision, niveau |
| Introduction principale | `sections[0]` : `id`, `category`, `"title": ""`, `blocks` | Une seule section **sans titre**, en tête, qui ne contient qu'un bloc `type: "intro"` (§ 13.1) |
| Section | `id`, `category`, `title`, `titleAr` *(facultatif)*, `blocks` | `category` vaut toujours `"course"` ; `titleAr` affiche la traduction arabe en vis-à-vis à droite (§ 13.6) |
| Introduction de section | `type`, `content` | `type: "intro"`, **premier bloc** de la section, sans `title`, sans `media`, sans `\blank{}` |
| Résultat | `uid`, `type`, `title`, `content` | `type: "text"`, titre de manuel (§ 5), contenu à compléter |
| Usages | `type`, `content` | `type: "cela_permet_de"`, tableau de phrases, **seulement après une proposition** |
| Application | `uid`, `type`, `difficulty`, `content` | `type: "application"`, difficulté entière de 1 à 5 |
| Illustration | `media` dans le bloc concerné | § 12 |

**Identifiants.** Gabarits : `<chapitre>-express-outil-01` pour les résultats, `<chapitre>-express-application-01` pour les applications, `<chapitre>-express-<sujet>` pour les sections. Uniques, lisibles, stables.

**Pas de numérotation visuelle** dans les titres (`A.`, `1.`, « Partie I », « Théorème 2 »). Pas de bloc vide pour « espacer ».

### 4.2 Ce que l'application fait toute seule

Ne rien écrire de ce qui suit : c'est généré.

- Pour un `text` **titré** : le titre centré, le bouton « Afficher / Masquer », le contenu masqué, des trous indépendants révélables.
- Pour `cela_permet_de` : le badge « Cela permet de : » et de petites puces bleues.
- Pour `application` : le badge « Exercice d'application », les étoiles de difficulté, la séparation énoncé / correction.
- Les marqueurs de listes, le passage en une colonne sur téléphone, la traduction des boutons en arabe.
- Pour chaque section pourvue d'un champ `titleAr` : l'alignement bilingue automatique en vis-à-vis (lettre + titre français à gauche, traduction arabe `dir="rtl"` à droite) et l'isolation LTR des formules LaTeX inline dans le titre arabe.

Ne **jamais** ajouter `collapsed`, `expanded`, `showButton`, `answer`, `question`, ni HTML. Ne créer ni type, ni composant, ni propriété de configuration.

### 4.3 Une fiche complète, de bout en bout

Ce modèle (suites géométriques) applique toutes les règles v3 : une **introduction principale** et des **introductions de section** en bloc `intro`, une **définition sans** « Cela permet de », une **proposition avec** « Cela permet de » en gras, des paragraphes autonomes, une application qui n'utilise que ce qui précède, un lexique court.

```json
{
  "header": {
    "title": "Suites géométriques · Révision Express",
    "titleAr": "المتتاليات الهندسية",
    "subtitle": "Reconnaître une suite géométrique, exprimer son terme général et l'utiliser",
    "context": "2BAC PC / SVT · Fiche de révision"
  },
  "lexique": [
    {
      "term": "Suite géométrique",
      "arabic": "متتالية هندسية",
      "category": "concept",
      "definition": "Suite où l'on passe d'un terme au suivant en multipliant toujours par le même nombre $q$.",
      "variants": ["suites géométriques"]
    },
    {
      "term": "Terme général",
      "arabic": "الحد العام",
      "category": "concept",
      "definition": "Expression de $u_n$ en fonction de $n$, qui donne directement n'importe quel terme."
    },
    {
      "term": "Montrer que",
      "arabic": "بيّن أن ؛ برهن أن",
      "category": "consigne",
      "definition": "Consigne qui demande une justification complète, pas seulement un résultat.",
      "variants": ["montrons que", "démontrer que", "prouver que"]
    }
  ],
  "sections": [
    {
      "id": "sg-express-intro",
      "category": "course",
      "title": "",
      "blocks": [
        {
          "type": "intro",
          "content": "Une suite géométrique décrit une grandeur qui est \\objectif{multipliée par le même nombre à chaque étape}, comme un capital placé à taux fixe. Cette fiche rappelle comment la reconnaître, comment calculer ses termes et comment s'en servir dans un exercice."
        }
      ]
    },
    {
      "id": "sg-express-definition",
      "category": "course",
      "title": "Définition d'une suite géométrique",
      "titleAr": "كيف نتعرّف على متتالية هندسية؟",
      "blocks": [
        {
          "type": "intro",
          "content": "Une suite géométrique se construit en multipliant toujours par le même nombre. Cette section rappelle comment la reconnaître."
        },
        {
          "uid": "sg-express-outil-01",
          "type": "text",
          "title": "Suite géométrique et raison",
          "content": "Une suite $(u_n)$ est géométrique quand on passe de chaque terme au suivant en multipliant par le même réel $q$, appelé \\blank{raison} :$$u_{n+1}=\\blank{q\\,u_n}\\quad\\text{pour tout }n\\in\\mathbb{N}$$"
        },
        {
          "uid": "sg-express-application-01",
          "type": "application",
          "difficulty": 1,
          "content": "\\qst{Soit $(u_n)$ la suite définie pour tout $n\\in\\mathbb{N}$ par $u_n=5\\times2^{n}$. Montrons que $(u_n)$ est géométrique.}\\par\\smallskip \\etape{Exprimer le terme suivant} Pour tout $n\\in\\mathbb{N}$ :$$u_{n+1}=5\\times2^{n+1}=\\blank{2\\,u_n}$$On passe donc d'un terme au suivant en multipliant toujours par le \\blank{même nombre}. \\etape{Conclure} Ainsi $(u_n)$ est géométrique, de raison $2$ et de premier terme $u_0=\\blank{5}$."
        }
      ]
    },
    {
      "id": "sg-express-terme-general",
      "category": "course",
      "title": "Terme général d'une suite géométrique",
      "titleAr": "كيف نحسب حدّاً من حدود متتالية هندسية؟",
      "blocks": [
        {
          "type": "intro",
          "content": "Le terme général donne directement n'importe quel terme de la suite. Cette section rappelle sa formule et ses usages."
        },
        {
          "uid": "sg-express-outil-02",
          "type": "text",
          "title": "Expression de $u_n$ en fonction de $n$",
          "content": "Soit $(u_n)$ une suite géométrique de raison $q$ et de premier terme $u_0$. Son terme général est, pour tout $n\\in\\mathbb{N}$ :$$u_n=\\blank{u_0\\,q^{n}}$$Plus généralement, pour tous entiers naturels $n$ et $p$, on a $u_n=u_p\\,q^{\\,\\blank{n-p}}$."
        },
        {
          "type": "cela_permet_de",
          "content": [
            "Calculer un terme \\textbf{éloigné} sans calculer les termes précédents ;",
            "Retrouver la \\textbf{raison} ou le premier terme à partir de deux termes connus ;",
            "Passer d'une relation de récurrence à une \\textbf{formule explicite}."
          ]
        },
        {
          "uid": "sg-express-application-02",
          "type": "application",
          "difficulty": 1,
          "content": "\\qst{Soit $(u_n)$ une suite géométrique de premier terme $u_0=3$ et de raison $q=2$. Calculons $u_5$.}\\par\\smallskip \\etape{Choisir la formule} On applique la formule du terme général $u_n=u_0\\,q^{n}$. \\etape{Calculer} \\begin{align*}u_5&=\\blank{u_0\\,q^{5}}\\\\&=3\\times2^{5}\\\\&=\\blank{96}.\\end{align*}"
        },
        {
          "uid": "sg-express-application-03",
          "type": "application",
          "difficulty": 3,
          "content": "\\qst{Une suite géométrique $(u_n)$ de raison $q>0$ vérifie $u_2=12$ et $u_4=48$. Déterminons $q$, puis $u_0$.}\\par\\smallskip \\etape{Calculer la raison} D'après la formule $u_n=u_p\\,q^{n-p}$ :\\begin{align*}u_4&=u_2\\,q^{\\blank{2}}\\\\48&=12\\,q^{2}\\\\q^{2}&=4.\\end{align*}Comme $q>0$, on retient $q=\\blank{2}$. \\etape{Calculer le premier terme} Comme $u_2=u_0\\,q^{2}$, on obtient $u_0=\\dfrac{12}{4}$. Ainsi $u_0=\\blank{3}$."
        }
      ]
    }
  ]
}
```

**Ce que cet exemple illustre :**

- L'introduction principale est une section **sans titre** qui ne contient qu'un bloc `intro` ; chaque section s'ouvre par son introduction `intro`, jamais par un `text` sans titre.
- Le résultat 1 est une **définition** : il n'a **pas** de « Cela permet de ». L'application qui le suit n'utilise que la définition.
- Le résultat 2 est une **proposition** : il a son « Cela permet de », avec un mot clé en gras par phrase et sans aucun chiffre.
- Chaque paragraphe nomme son objet dès la première phrase (« Une suite $(u_n)$ est géométrique quand… », « Soit $(u_n)$ une suite géométrique… ») : il se comprend sans le titre.
- L'application 1 a un **trou de raisonnement** (« le même nombre »). L'application 3 en a un aussi (« Comme $q>0$, on retient $q=\ldots$ »).
- Aucune réponse de trou n'est visible ailleurs dans son bloc.

---

## 5. Titres : ceux d'un manuel **[v4]**

### 5.1 La règle

Un titre **nomme** ce que l'élève va lire, avec les mots de son manuel. Il doit pouvoir le retrouver dans
son cahier, dans le livre de la classe et dans l'énoncé d'un devoir. Ce n'est jamais une question.

| Le bloc contient… | Le titre est… | Exemples |
|:------------------|:--------------|:---------|
| Une **définition**, un objet | un nom | « Nombre dérivé », « Définition de $a^x$ », « Fonction paire » |
| Une **propriété**, un **théorème** | son nom, ou ce qu'il relie | « Théorème des gendarmes », « Signe de la dérivée et variations » |
| Une **formule** | ce qu'elle calcule | « Distance d'un point à un plan », « Dérivée d'un produit » |
| Une **méthode** | un verbe à l'**infinitif** | « Étudier la monotonie d'une suite » |
| Une **démonstration**, un **exemple** | le genre, puis l'objet | « Démonstration : unicité de la limite », « Exemple : la fonction $\ln$ » |

Le rappel de mémoire vient des **trous** (§ 7), pas du titre.

### 5.2 Section, sous-paragraphe, méthode

- **Section** (« A. ») : la grande notion, telle qu'elle figure au sommaire d'un manuel. « Asymptotes et
  branches infinies », pas « Que fait la courbe au loin ? ».
- **Sous-paragraphe** (« 1. ») : une seule notion de cette section. Ne pas répéter le titre de la section :
  sous « Suites arithmétiques », écrire « Somme de termes consécutifs ».
- **Méthode** (`cadre`) : `"title": "Méthode : Résoudre une équation avec $\\ln$"`. Le mot « Méthode »
  devient un badge ; le verbe dit ce que l'élève saura faire. Le contenu est en étapes, chacune à l'infinitif.

### 5.3 Règles de qualité

| # | Règle |
|:-:|:------|
| 1 | **2 à 7 mots**, une seule notion, une majuscule au premier mot seulement : « Suites numériques », pas « Suites Numériques » |
| 2 | **Le mot du programme** (§ 14.4) : « point d'inflexion », « suite majorée », « limites usuelles » |
| 3 | **Précis** : « Tangente à un cercle », pas « La droite qui touche » ; « Condition suffisante d'extremum », pas « Attention au maximum » |
| 4 | **Exact** : le titre dit ce que le bloc contient, ni plus, ni moins. « Condition nécessaire » et « condition suffisante » ne s'échangent pas |
| 5 | Une formule courte est permise : « Équation $x^n=a$ ». Pas de `\displaystyle`, pas de trou, pas de `\mathqst{}` |
| 6 | Ni numéro (« 1. », « Partie 2 »), ni image (« Le papillon »), ni tournure orale (« Et si… », « Comment faire ») |
| 7 | En 2e bac et en 1re bac Sc. Math, partir de l'**intitulé officiel** (`doc/programme/`) et l'écrire comme un manuel : « Produit scalaire dans l'espace », « Étude analytique de la sphère », « Théorème des accroissements finis » |
| 8 | `court` (le sommaire) reprend le titre s'il a moins de 32 caractères ; sinon, un nom plus bref, jamais coupé par « … » |

### 5.4 Avant / après

| Titre faible | Titre de manuel | Défaut corrigé |
|:-------------|:----------------|:---------------|
| Quelle pente en un point ? | Nombre dérivé et tangente en un point | Question, notion absente |
| Et si les deux côtés diffèrent ? | Dérivabilité à gauche et à droite | Se comprend seulement après lecture |
| Une borne qui avance | Primitive qui s'annule en $a$ | Image, pas une notion |
| Comment étudier le signe ? | Méthode : Dresser un tableau de signes | Verbe à l'infinitif, objet nommé |
| Que garantit le TVI ? | Énoncé du théorème | Le nom du théorème est déjà celui de la section |

### 5.5 Le test de lecture des titres

Lire la fiche en ne lisant **que** les titres. La liste doit se lire comme **le sommaire d'un chapitre** de
manuel : définition, propriétés, méthodes, applications. Si deux titres disent la même chose ou si une étape
manque, la structure est à revoir. `tests/titres_revisions.test.mjs` refuse les questions, les titres trop
longs et les noms coupés.

---

## 6. Rédiger le paragraphe d'un résultat **[v3]**

Le paragraphe masqué est ce que l'élève relit le plus souvent. Il doit être **autonome**, **découpé en idées** et **exact**.

### 6.1 Le paragraphe autonome

**Règle.** Un élève qui lit le paragraphe **sans le titre** doit savoir de quoi il parle et ce qu'il affirme.

**La première phrase nomme l'objet.** Elle commence par le sujet mathématique (« La fonction $\ln$… », « Soit $f$ continue sur… », « Une suite $(u_n)$ est… », « Les nombres $C_n^p$… »). Elle ne commence jamais :

- par un renvoi au titre : « Ces… », « Cette… », « Ce… », « Cela… », « Il… », « Elle… » (« Il y a… », « Il existe… », « Il suffit… » restent possibles) ;
- par une formule display (`$$…$$`) : une phrase dit d'abord de quoi il s'agit ;
- par une formule seule (« $E(x)$ est… ») : dire d'abord « La partie entière d'un réel $x$, notée $E(x)$, est… ».

| Avant (dépend du titre) | Après (autonome) |
|:------------------------|:-----------------|
| Ces trois limites servent à lever des formes indéterminées. | Trois limites trigonométriques en $0$ sont à connaître. Elles servent à lever des formes indéterminées. |
| Chaque fonction est dérivable sur l'intervalle indiqué : (tableau) | Le tableau donne la dérivée de chaque fonction de référence, sur l'intervalle où elle est dérivable : (tableau) |
| Pour étudier la suite : (étapes) | Pour étudier une suite définie par $u_{n+1}=f(u_n)$ sur un intervalle $I$ : (étapes) |
| `$$\lim_{x\to+\infty}\ln x=+\infty\ldots$$` | Aux bornes de son domaine, la fonction $\ln$ a pour limites : `$$…$$` |
| $E(x)$ est le plus grand entier inférieur ou égal à $x$. | La partie entière d'un réel $x$, notée $E(x)$, est le plus grand entier relatif inférieur ou égal à $x$. |
| Le nombre de choix dépend du tirage : (tableau) | Pour dénombrer les choix de $p$ objets parmi $n$, l'outil dépend du type de tirage : (tableau) |

**Le test.** Cacher le titre, lire le paragraphe à voix haute. Si la première phrase oblige à revenir au titre, la réécrire.

### 6.2 Une idée par ligne : `\par` ou puces

Un paragraphe qui enchaîne trois idées dans le même bloc de texte n'est pas lu : l'élève ne voit pas où une idée finit.

| Le paragraphe contient… | Écriture | Exemple |
|:------------------------|:---------|:--------|
| **Une** idée | Une ou deux phrases, sans coupure | Définition simple |
| **Deux** idées distinctes (un énoncé et une remarque, un énoncé et sa réciproque fausse) | Deux phrases séparées par `\par` | « Si $f$ est dérivable en $x_0$, alors $f$ est continue en $x_0$.\par La réciproque est fausse : … » |
| **Trois cas ou plus** du même type (« si $f'\ge0$… », « si $f'\le0$… », « si $f'>0$ sauf… ») | Phrase d'introduction terminée par « : », puis `\par\smallskip` et `\begin{itemize}` | § 6.3 |
| Des **étapes ordonnées** | Méthode en `\begin{enumerate}` (§ 9.7) | Étude d'une suite récurrente |
| Une **formule centrale** | Phrase qui l'annonce, puis `$$…$$` | Terme général |

**Repères mesurables** (le linter les vérifie, § 16.2) :

- trois phrases commençant par « Si » dans le même paragraphe : passer en puces ;
- quatre phrases ou plus dans un même paragraphe : couper par `\par` ou par des puces ;
- une liste de moins de trois puces : écrire des phrases séparées par `\par`.

### 6.3 Écrire une liste à puces correcte

```
Phrase d'introduction qui dit ce que la liste contient :\par\smallskip\begin{itemize}\item premier cas ;\item deuxième cas ;\item troisième cas.\end{itemize}
```

| Règle | Pourquoi |
|:------|:---------|
| La phrase d'introduction nomme le contenu de la liste et se termine par « : » | Sans elle, la liste n'a pas de sujet |
| `\par\smallskip` juste avant `\begin{itemize}` | Espace régulier avant la liste |
| **3 puces au moins** | Deux idées s'écrivent en deux phrases |
| Chaque puce est un **fragment parallèle** : même construction grammaticale | Elles se comparent d'un coup d'œil |
| Puce en minuscule, « ; » à la fin, « . » à la dernière | Une seule phrase découpée |
| Une puce = un cas, jamais deux | Sinon on revient au pavé |
| Les trous restent possibles dans les puces | 1 à 3 trous pour tout le résultat |

**Avant** (un seul paragraphe, trois idées) :

> Pour tout $x\in D_f$, on vérifie d'abord que $2a-x\in D_f$. La droite $x=a$ est axe de symétrie de $\mathcal{C}_f$ si $f(2a-x)=f(x)$. Le point $\Omega(a;b)$ est centre de symétrie de $\mathcal{C}_f$ si $f(2a-x)+f(x)=2b$.

**Après** (introduction, puis trois puces parallèles) :

> Soient $a$ et $b$ deux réels. Pour prouver une symétrie de $\mathcal{C}_f$ :
> - on vérifie d'abord que, pour tout $x\in D_f$, $2a-x\in D_f$ ;
> - la droite d'équation $x=a$ est un axe de symétrie de $\mathcal{C}_f$ si, pour tout $x\in D_f$, $f(2a-x)=f(x)$ ;
> - le point $\Omega(a;b)$ est un centre de symétrie de $\mathcal{C}_f$ si, pour tout $x\in D_f$, $f(2a-x)+f(x)=2b$.

En JSON :

```json
{
  "uid": "deriv-express-outil-14",
  "type": "text",
  "title": "Axe de symétrie et centre de symétrie",
  "content": "Soient $a$ et $b$ deux réels. Pour prouver une symétrie de $\\mathcal{C}_f$ :\\par\\smallskip\\begin{itemize}\\item on vérifie d'abord que, pour tout $x\\in D_f$, $2a-x\\in D_f$ ;\\item la droite d'équation $x=a$ est un axe de symétrie de $\\mathcal{C}_f$ si, pour tout $x\\in D_f$, $\\blank{f(2a-x)=f(x)}$ ;\\item le point $\\Omega(a;b)$ est un centre de symétrie de $\\mathcal{C}_f$ si, pour tout $x\\in D_f$, $f(2a-x)+f(x)=\\blank{2b}$.\\end{itemize}"
}
```

### 6.4 Remarques et pièges dans le paragraphe

Une remarque courte du manuel (« Attention : … », « La réciproque est fausse ») ne crée pas de bloc. Elle devient une **dernière phrase** du résultat concerné, après `\par` :

> Deux événements $A$ et $B$ sont indépendants si et seulement si $P(A\cap B)=P(A)\times P(B)$.\par Attention : indépendants ne veut pas dire incompatibles.

Un piège important, qui mérite sa propre question, devient un résultat de la famille « distinction » (§ 5.2).

### 6.5 `\textbf` dans un résultat

Pas de `\textbf{}` dans le paragraphe d'un résultat : les trous portent déjà l'emphase. Le gras est réservé aux « Cela permet de » (§ 8.3) et aux étiquettes d'étapes d'une correction (§ 9.4).

---

## 7. Choisir les trous

Un trou demande un **rappel utile**, pas un mot caché au hasard. Les `\blank{}` sont autorisés dans les **résultats** et dans les **applications**. Ils sont **interdits** dans les titres, dans `cela_permet_de`, dans les blocs `intro` et dans les définitions du lexique.

### 7.1 Syntaxe

| Le trou est écrit… | Argument attendu | Correct | Interdit |
|:-------------------|:-----------------|:--------|:---------|
| dans le texte (hors maths) | Texte libre, maths avec leurs `$` | `\blank{raison}` · `\blank{continue sur $\mathbb{R}$}` | `\blank{}` vide |
| dans une formule `$...$` | **Maths seulement**, sans `$` | `$\blank{f(a)}$` | `$\blank{continue sur $\mathbb{R}$}$` |
| un mot français **dans** une formule | `\text{...}` | `$\blank{\text{continue}}$` | `$\blank{continue}$` (italique mathématique) |
| dans une cellule de tableau | Maths, macro admise | `\blank{\plus}` · `\blank{f(\alpha)}` | `& $\blank{2}$ &` |
| dans une formule encadrée | Admis et cliquable | `\boxed{\lim_{x\to a}f(x)=\blank{f(a)}}` | n/a |

La réponse est **dans** `\blank{...}`. Ce n'est ni un champ de saisie corrigé, ni une protection des réponses contre la lecture du JSON.

### 7.2 Quatre questions avant de placer un trou

1. **Que faut-il savoir sans regarder pour refaire ce résultat ?** C'est le noyau : le trou est là.
2. **Quelle erreur typique commet-on sur ce résultat ?** Le trou se pose dessus.
3. **La réponse est-elle courte, précise et vérifiable d'un coup d'œil ?**
4. **Reste-t-il assez de contexte, sans que la réponse figure à côté ?**

Si une seule réponse est « non », déplacer ou supprimer le trou.

### 7.3 Les cibles, par ordre de priorité

| Priorité | Cible | Exemple de réponse |
|:--------:|:------|:-------------------|
| 1 | **Hypothèse essentielle** | `\text{continue}` · `g(x)\neq0` |
| 2 | **Force de la conclusion** | `\text{au moins}` · `\text{exactement}` |
| 3 | **Sens ou ordre** | `[f(b);f(a)]` · `\text{décroissante}` |
| 4 | **Condition d'unicité** | `\text{strictement monotone}` |
| 5 | **Formule clé** (un membre, pas toute la formule) | `f(a)` · `u_0\,q^{n}` |
| 6 | **Étape décisive d'un calcul** | `(x-1)(x+1)` · `3x^{2}+1` |
| 7 | **Valeur ou conclusion finale** | `2` · `\text{unique}` |

Dans un **résultat**, viser les priorités 1 à 5. Les priorités 6 et 7 appartiennent plutôt aux applications.

### 7.4 Nombre et répartition

| Où | Nombre | Remarque |
|:---|:------:|:---------|
| Résultat | **1 à 3** | Repère pédagogique, pas un quota |
| Application | **2 à 5** (6 au maximum) | Au moins **un trou de raisonnement** |
| Tableau | **3 au plus** | Jamais sur l'intitulé de ligne, jamais sur `\minf` ou `\pinf`, jamais deux dans la même colonne |

### 7.5 Les erreurs de placement

| Erreur | Correction |
|:-------|:-----------|
| Trou sur un verbe ou un mot de liaison | Choisir un objet mathématique |
| Trou sur une donnée de l'énoncé | Laisser visible |
| Trou trivial isolé : `$\ln(e)=\blank{1}$` | Le relier à un calcul décisif |
| **Réponse visible ailleurs dans le bloc** | Reformuler, ou déplacer le trou (§ 7.6) |
| **Trous en cascade** : trois égalités consécutives toutes masquées | Masquer la première et la dernière |
| Toute la formule masquée | Masquer un membre ou une condition |
| Tous les indices masqués | Garder variables et contexte |
| Quantificateur ou condition de validité supprimés | Les garder écrits, même autour d'un trou |

### 7.6 Le test du double relu

1. **Tous les trous masqués** : le résultat reste-t-il compréhensible ?
2. **Tous les trous révélés** : le résultat est-il complet et exact, avec ses hypothèses ?
3. **Un trou à la fois** : la réponse d'un trou est-elle lisible ailleurs dans le même bloc ? Si oui, déplacer le trou.

**[v3] Cas réels corrigés.** Ils montrent qu'une fuite se cache souvent dans une formule voisine :

| Fuite | Correction |
|:------|:-----------|
| $(e^{x})'=\blank{e^{x}}$ : la réponse est la fonction elle-même, visible partout | Garder la formule visible et trouer la conséquence : « la fonction $\exp$ est strictement \blank{croissante} » |
| $\sqrt[n]{a}\times\sqrt[n]{b}=\ldots$ puis $\sqrt[np]{a^{p}}=\blank{\sqrt[n]{a}}$ | Trouer une autre propriété : $\sqrt[n]{\sqrt[p]{a}}=\blank{\sqrt[np]{a}}$ |
| Ligne $\dfrac{u'}{2\sqrt{u}}$ et primitive $\blank{\sqrt{u}}$ | Ligne $\dfrac{u'}{\sqrt{u}}$ et primitive $\blank{2\sqrt{u}}$ |
| « Si cette différence est positive, la suite est \blank{croissante}… la suite est décroissante » | « …la suite décroît » |
| « f est \blank{continue}… f est continue » | Trouer l'hypothèse une seule fois |

Le linter signale les fuites les plus visibles dans les résultats (§ 16.2) ; la relecture fait le reste.

---

## 8. « Cela permet de » **[v3]**

Ce bloc répond à une seule question de l'élève : **« Dans quels exercices vais-je me servir de cette proposition ? »** Il ne résume pas le résultat, il ne le démontre pas, il ne donne pas d'exemple : il nomme des **situations d'exercice**.

### 8.1 Quand l'écrire

| Le résultat qui précède est… | « Cela permet de » ? |
|:-----------------------------|:--------------------:|
| Une **proposition**, un **théorème**, une **propriété**, une **formule** à utiliser | **oui** |
| Une **définition** (« Quand dit-on… ? », « Qu'appelle-t-on… ? », « Comment définit-on… ? ») | **non** |
| Une **méthode** à étapes (`enumerate`) | **non** : la méthode est déjà une action |
| Une **remarque** ou un piège court | **non** |

**Arbre de décision**

```
Le résultat affirme-t-il quelque chose qu'on UTILISE pour justifier ou calculer ?
├── non : définition, notation, méthode, remarque  →  pas de « Cela permet de »
└── oui : proposition, théorème, formule
      └── Peut-on nommer 2 à 4 situations d'exercice DIFFÉRENTES où il sert ?
            ├── oui  →  « Cela permet de », placé juste après le résultat
            └── non  →  le résultat est trop étroit : le fusionner avec un voisin
```

### 8.2 Ce qu'une phrase doit dire

Chaque phrase décrit **une famille de questions d'exercice** que la proposition permet de traiter, en restant **générale**.

**Forme** : `Verbe à l'infinitif` + `objet de l'exercice` + (contexte d'usage). Exemples : « Lever une **forme indéterminée** $\dfrac{0}{0}$ en $0$ qui contient une exponentielle ; », « Justifier qu'une équation admet **une unique solution** sur un intervalle ; ».

**Les quatre tests d'une bonne phrase**

| Test | Question | Une phrase qui échoue |
|:-----|:---------|:----------------------|
| **Situation** | Peut-on citer une question de BAC qui commence ainsi ? | « Comprendre la continuité. » |
| **Généralité** | La phrase reste-t-elle vraie pour **tous** les exercices de ce type, sans chiffre ni fonction précise ? | « Calculer $\lim\frac{\sin3x}{x}$ en posant $t=3x$. » |
| **Lien** | La proposition qui précède suffit-elle à traiter cette situation ? | « Étudier les variations d'une suite » après la formule du terme général seule |
| **Progression** | La situation n'utilise-t-elle que des chapitres déjà étudiés ? | « Calculer une intégrale » dans la fiche de dérivation |

**Inspiration.** Les meilleures phrases s'inspirent des encadrés « Méthode » et « Savoir-faire » des grands manuels et des « Capacités attendues » du programme (§ 2.4), mais **sans** recopier la méthode ni son exemple : on garde **la situation**, on laisse **la recette** à l'application.

### 8.3 Forme et mise en valeur

- `content` est un **tableau de 2 à 4 chaînes**, une situation par chaîne, **110 caractères au plus** chacune.
- Le badge « Cela permet de : » est généré : **pas de `title`**, et ne pas le répéter dans `content`.
- Chaque phrase commence par une **majuscule** et un **verbe à l'infinitif** : *Calculer, Déterminer, Justifier, Montrer, Résoudre, Comparer, Reconnaître, Lever, Étudier, Interpréter, Dériver, Tracer, Encadrer*.
- Ponctuation : « ; » après les premières phrases, « . » après la dernière.
- **[v3] Un ou deux mots clés en `\textbf{}` par phrase** : le mot qui désigne la situation (*forme indéterminée, unique solution, asymptote, tableau de variations, au moins*). Jamais le verbe initial (la phrase doit commencer par une majuscule non grasse), jamais toute la phrase, jamais une formule.
- Aucun `\blank{}`, aucune correction, aucune preuve, aucun calcul. Formules **courtes** admises (`$f'$`, `$e^{u(x)}$`).
- Pas de puce, de coche ou de numéro saisi : l'interface les génère.

### 8.4 Avant / après

| Défaut | Avant | Après |
|:-------|:------|:------|
| Trop vague | Utiliser la formule des limites. | Lever les formes $\dfrac{0}{0}$ en $0$ qui contiennent des fonctions **trigonométriques** ; |
| Exemple explicite | Calculer $\lim_{x\to0}\frac{\sin 3x}{x}$ en posant $t=3x$. | Calculer des limites de la forme $\dfrac{\sin(ax)}{x}$ par un **changement de variable** ; |
| Exemple déguisé (« comme… ») | Calculer une probabilité inverse, comme $P_B(A)$. | Calculer ensuite une probabilité conditionnelle « **inverse** », de $P_A(B)$ vers $P_B(A)$. |
| Méthode recopiée | Factoriser par $x^{n}$, puis utiliser $\lim\frac{1}{x}=0$. | Repérer le **terme de plus haut degré** d'une expression en $n$ ; |
| Après une définition | (après « Définition de la partie entière ») Calculer $E(x)$. | Pas de « Cela permet de ». Si le bloc contient une propriété, retitrer en proposition (§ 5.2) |
| Renvoi en avant | (fiche de dérivation) Calculer une intégrale à l'aide d'une primitive. | Trouver la primitive qui prend une **valeur donnée** en un point. |
| Sans mot clé en gras | Comparer deux intégrales sur le même segment ; | Comparer deux **intégrales** sur le même segment ; |
| Mot hors programme | Utiliser les **croissances comparées**. | Lever une **forme indéterminée** grâce aux **limites fondamentales** ; |

### 8.5 « Cela permet de » et applications

- **L'application qui suit mobilise au moins une des situations listées.** Sinon, la liste promet ce que l'exercice ne vérifie pas.
- Varier les verbes d'une proposition à l'autre. Une phrase identique sous deux résultats n'est plus lue.
- Un résultat qui **nuance** un autre (l'unicité après l'existence) a ses propres situations : distinguer, justifier.

---

## 9. Applications : choix, difficulté, corrections

### 9.1 Choisir les exemples et les ordonner **[v3]**

- **Tout exemple de la source devient une `application`**, placée après le résultat qu'il exerce. **Aucune donnée n'est inventée.** Les coquilles sont corrigées et signalées (§ 2.6).
- **Typique et classique.** Si la source offre plusieurs exemples pour un même résultat, garder d'abord ceux qui ressemblent aux questions du BAC (existence et unicité par le TVI, étude d'une branche infinie, limite par changement de variable, loi binomiale), puis ceux qui montrent un piège.
- **Un exercice = une idée dominante.** Si l'exemple mêle trois résultats, le placer après le dernier et en alléger l'énoncé.
- **Ordre** : difficulté croissante dans la section. L'application d'une définition vient avant celle d'une proposition qui l'utilise.
- **N'utiliser que ce qui précède** : aucune application ne s'appuie sur un résultat placé plus loin dans la fiche ou dans un chapitre suivant.
- Verbes de l'énoncé, ceux du BAC : « Montrons que », « Vérifions que », « Déterminons », « Calculons », « Déduisons-en ».

### 9.2 Structure du `content`

1. Un **énoncé complet** dans `\qst{...}` : contexte, données, consigne.
2. Une séparation `\par\smallskip`.
3. Une **résolution découpée en 2 à 5 étapes**, chacune ouverte par `\etape{Titre}`, avec des trous ciblés et une **dernière étape qui conclut** (§ 9.5).

`\qst{...}` est structurel : ne pas écrire « Question : », « Réponse : » ou « Correction : ».

**Ce que voit l'élève.** Un clic sur l'icône de correction ouvre la **correction guidée** : une seule étape à l'écran, les précédentes restent visibles en retrait, une barre de progression et deux boutons (← →, ✓ à la fin) ; le reste de la fiche s'atténue. Le **titre d'étape n'est pas affiché** : il sert à l'auteur pour penser le découpage et aux lecteurs d'écran. Chaque étape doit donc **se comprendre seule**, sans son titre.

### 9.3 L'échelle de difficulté

| `difficulty` | Niveau | Exemple (théorème des valeurs intermédiaires) |
|:------------:|:-------|:----------------------------------------------|
| `1` | Application immédiate, une étape | Calculer $f(1)$ et $f(2)$ pour $f(x)=x^2-2$ et comparer les signes |
| `2` | Calcul ou raisonnement simple, guidé | Montrer que $x^2-2=0$ admet une solution dans $[1;2]$ |
| `3` | Plusieurs étapes, niveau standard BAC | Existence **et** unicité pour $x^3+x-1=0$ dans $]0;1[$ |
| `4` | Combinaison d'idées ou changement de représentation | Compter les solutions de $f(x)=m$ à partir du tableau de variations |
| `5` | Synthèse, forte autonomie | Discuter, selon $m$, le nombre de solutions |

Si la source ne donne aucun indice de niveau, choisir `3`. Ne jamais omettre `difficulty`.

### 9.4 Rédiger la correction

| # | Règle |
|:-:|:------|
| 1 | **Une idée par ligne** : un calcul, ou une phrase |
| 2 | `\etape{Titre}` ouvre chaque **étape** ; `\par` sépare deux **lignes** d'une même étape |
| 3 | **Titre d'étape = un verbe à l'infinitif + son objet**, 2 à 5 mots, **sans formule** : `\etape{Calculer le discriminant}`, pas `\etape{Calcul de $\Delta$}` |
| 4 | **Première phrase de l'étape autonome** : elle dit ce qu'on fait (« On regroupe les termes en $z$… »), car le titre n'est pas affiché |
| 5 | **Ouvrir par un connecteur** : *Or*, *Donc*, *D'où*, *Comme*, *D'après* |
| 6 | **Ne rien sauter**, même l'« évident » |
| 7 | **Conclure par une phrase** qui dit le résultat |
| 8 | **[v3] Écrire les limites avec `\lim`**, jamais avec une flèche (§ 10.2) |
| 9 | Aucun commentaire méta : « comme prévu », « évidemment » |

**Interdits.** `Étape 1 :` ou `Conclusion :` écrits dans le texte (le découpage vient de `\etape`), `\textbf{…:}` pour nommer une étape, `\begin{enumerate}` dans une correction découpée en étapes, `D.A.`, le tiret long, `$\Rightarrow$` pour dire *donc*, les coches. `\boxed{}` avec parcimonie : un seul résultat central par application.

| Situation | Écriture |
|:----------|:---------|
| Deux calculs successifs, même raisonnement | `\par` dans la même étape |
| Changement d'étape | `\etape{Titre}` |
| Calculs en chaîne | `\begin{align*}...&=...\\&=...\end{align*}` dans une étape |

### 9.5 Découper la correction en étapes : dégager, décortiquer **[v3]**

Une étape est **une décision** de l'élève : choisir un outil, traduire une condition, faire un calcul, interpréter un résultat, conclure. Découper, c'est rendre visible chaque décision, pour que l'élève voie **pourquoi** on fait chaque chose, et pas seulement **quoi**.

**Combien ?** **2 à 5 étapes**, jamais plus. Moins de 2 : la correction est trop courte pour être guidée (application de difficulté 1, garder 2 étapes : calcul, conclusion). Plus de 5 : regrouper deux calculs du même raisonnement, ou scinder l'application.

**Dégager les étapes, en quatre questions** (à se poser sur la correction rédigée d'un seul bloc) :

1. **Quel outil ?** Quelle définition, propriété ou formule déclenche la résolution ? → une étape « Choisir la méthode » ou « Traduire … » si ce choix est le cœur de l'exercice.
2. **Quelle traduction ?** L'énoncé en mots devient-il une égalité, un système, une condition sur $\text{Re}$ ou $\text{Im}$, une égalité de vecteurs ? → une étape « Traduire … ».
3. **Quels calculs ?** Regrouper les lignes d'un même calcul ; couper quand **l'objet calculé change** (le discriminant, puis les racines). → une étape par objet calculé.
4. **Quelle conclusion ?** Une phrase qui répond exactement à la consigne, avec son ensemble ou sa nature (droite, cercle, triangle rectangle isocèle…), éventuellement une vérification. → toujours la **dernière étape**.

**Règles du découpage.**

| # | Règle |
|:-:|:------|
| 1 | Une étape tient en **1 à 3 lignes** de calcul ou de texte, ou **un** `align*` |
| 2 | Les **trous** se répartissent : au plus **2 par étape**, et l'étape décisive en porte un |
| 3 | Plusieurs questions dans l'énoncé : titre préfixé `Question 1 · …`, `Question 2 · …` ; chaque question a **au moins une** étape ; total toujours ≤ 5 |
| 4 | Une remarque utile (valeur interdite, cas particulier $M=A$) forme sa propre étape **au début**, pas en fin de correction |
| 5 | Ajouter une étape « Conclure et vérifier » quand une vérification courte existe (remplacer dans l'énoncé, recalculer un module) |
| 6 | `\etape{…}` s'écrit **hors formule** et **hors accolades** : jamais dans `$…$`, `\textbf{…}` ou `\qst{…}` |

**Catalogue d'étapes par type d'exercice** (nombres complexes ; adapter les titres au chapitre) :

| Type d'exercice | Étapes types |
|:----------------|:-------------|
| Égalité de deux complexes | Traduire l'égalité → Écrire le système → Substituer et résoudre → Conclure et vérifier |
| Forme algébrique d'un quotient, équation du premier degré | Regrouper les inconnues → Diviser par le conjugué → Conclure |
| Alignement, parallélogramme, barycentre | Traduire la figure (ou Vérifier l'existence) → Passer aux affixes → Calculer → Conclure |
| Ensemble de points ($Z$ réel, imaginaire pur, $\lvert z-a\rvert=\lvert z-b\rvert$) | Poser $z=x+iy$ ou Interpréter → Développer → Traduire la condition → Conclure (nature de l'ensemble) |
| Module, argument, forme trigonométrique ou exponentielle | Calculer le module → Factoriser par le module → Reconnaître l'angle → Conclure |
| Puissance (Moivre) | Forme trigonométrique → Élever à la puissance → Réduire l'argument → Conclure |
| Équation du second degré | Calculer le discriminant → (Étudier son signe) → Appliquer les formules → Conclure |
| Équation de degré 3 avec racine imaginaire pure | Poser l'inconnue → Annuler les deux parties → Factoriser → Résoudre le second degré → Conclure |
| Linéarisation (Euler) | Formules d'Euler → Regrouper → Développer → Revenir aux sinus (cosinus) → Conclure |
| Transformation (translation, rotation, homothétie) | Écrire la relation → Développer → Image (ou antécédent) du point |

**Exemple.** Correction d'un seul bloc, puis découpée :

```text
Avant : Deux complexes sont égaux si et seulement si ils ont mêmes \blank{parties réelles}
        et mêmes parties imaginaires : \begin{align*}…\end{align*} On obtient …

Après : \etape{Traduire l'égalité} Deux complexes sont égaux si et seulement si ils ont mêmes
        \blank{parties réelles} et mêmes parties imaginaires. On repère $\text{Re}(z_1)=x-1$, …
        \etape{Écrire le système} $$z_1=z_2\iff\blank{x-1=y}\quad\text{et}\quad y+2=-2x.$$
        \etape{Substituer et résoudre} On remplace $y$ par $x-1$ dans la seconde équation : …
        \etape{Conclure et vérifier} $z_1=z_2$ pour $x=-\dfrac{1}{3}$ et $y=-\dfrac{4}{3}$. Vérification : …
```

**Contrôle.** Lire seulement les titres d'étapes : ils doivent former **le plan de résolution** que l'élève pourrait réciter (« discriminant, racines, factorisation »). Puis lire chaque étape sans son titre : elle doit rester claire.

### 9.6 Plusieurs questions courtes : les colonnes

Pour un énoncé qui aligne **2 à 4 questions courtes et indépendantes**, encadrer la liste par `\begin{columns}...\end{columns}`. Chaque question tient sur 1 à 2 lignes. **Jamais dans la correction**, **aucun trou dans l'énoncé en colonnes**.

```json
{
  "uid": "etude-express-application-04",
  "type": "application",
  "difficulty": 2,
  "content": "\\qst{Soit $f(x)=x^{2}-4x+3$.\\begin{columns}\\begin{enumerate}\\item Calculer $f(0)$.\\item Résoudre $f(x)=0$.\\item Déterminer $f'(x)$.\\end{enumerate}\\end{columns}}\\par\\smallskip \\etape{Question 1 · Calculer f(0)} On remplace $x$ par $0$ : $f(0)=\\blank{3}$. \\etape{Question 2 · Factoriser} On factorise : $x^{2}-4x+3=\\blank{(x-1)(x-3)}$, donc les solutions sont $1$ et $3$. \\etape{Question 3 · Dériver} On dérive terme à terme : $f'(x)=\\blank{2x-4}$."
}
```

### 9.7 Méthodes : un résultat à étapes

Une méthode est un **résultat titré** par un verbe à l'infinitif (« Étudier une suite récurrente ») dont le contenu est une phrase d'introduction autonome suivie d'un `\begin{enumerate}` de **3 à 5 étapes**, chacune commençant par un **infinitif** et tenant en **22 mots au plus**. Les trous portent sur l'étape décisive ou le critère. Pas d'exemple chiffré. **Pas de « Cela permet de »** après une méthode.

```json
{
  "uid": "suites-express-outil-14",
  "type": "text",
  "title": "Étudier une suite récurrente $u_{n+1}=f(u_n)$",
  "content": "Pour étudier une suite définie par $u_{n+1}=f(u_n)$ sur un intervalle $I$ :\\begin{enumerate}\\item Calculer $u_1$ et $u_2$ pour deviner le comportement.\\item Montrer par récurrence que $u_n$ reste dans un intervalle \\blank{stable}.\\item Étudier le signe de $\\blank{u_{n+1}-u_n}$ pour obtenir le sens de variation.\\item Si la suite converge et si $f$ est continue, montrer que la limite $\\ell$ vérifie $\\blank{f(\\ell)=\\ell}$.\\end{enumerate}"
}
```

---

## 10. Notations et formules **[v3]**

Une formule fausse ou mal écrite apprend une erreur. Cette section rassemble les règles de notation vérifiées sur les sept fiches.

### 10.1 Les limites : toujours complètes

**Règle.** Une limite s'écrit toujours avec sa variable et la valeur vers laquelle elle tend : `\lim_{x\to a}`, `\lim_{x\to+\infty}`, `\lim_{n\to+\infty}`, `\lim_{x\to x_0^{+}}`.

| Faux | Juste |
|:-----|:------|
| `\lim u_n=\ell` | `\displaystyle\lim_{n\to+\infty}u_n=\ell` |
| `\lim_{b^{-}}f` | `\displaystyle\lim_{x\to b^{-}}f(x)` |
| `\lim f(x)` (sans indice) | `\displaystyle\lim_{x\to a}f(x)` |

Le linter refuse (erreur) toute limite sans « variable `\to` valeur ».

### 10.2 Jamais de limite écrite avec une flèche

Le programme écrit une limite avec `\lim`. La flèche sert seulement à dire qu'une **variable** tend vers une valeur.

| À éviter | À écrire |
|:---------|:---------|
| $t^{2}e^{t}\to0$ | $\displaystyle\lim_{t\to-\infty}t^{2}e^{t}=0$ |
| Comme $e^{2x}\to0$, … | Comme $\displaystyle\lim_{x\to-\infty}e^{2x}=0$, … |
| $\dfrac{e^{t}-1}{t}\to1$ | $\displaystyle\lim_{t\to0}\dfrac{e^{t}-1}{t}=1$ |
| *admis* : « on pose $t=2x$ ; quand $x\to-\infty$, $t\to-\infty$ » | la flèche porte sur une variable seule |

### 10.3 `\displaystyle` : où et quand

| Endroit | Règle | Pourquoi |
|:--------|:------|:---------|
| Formule **en ligne** dans un paragraphe, une puce, une correction, une compétence | `$\displaystyle\lim_{x\to a}…$`, `$\displaystyle\int_a^b…$`, `$\displaystyle\sum…$` | Sans lui, l'indice et les bornes se tassent à droite, illisibles sur téléphone |
| Formule **display** `$$…$$` | Rien à ajouter | Déjà en grand format |
| **Cellule de tableau** | `\displaystyle` devant chaque `\lim`, `\int`, `\sum` | Les cellules sont en petit format |
| **Titre** | Jamais | Il grossit la ligne du titre |
| Un seul `\displaystyle` suffit par formule en ligne | `$\displaystyle\lim_{x\to0}\dfrac{\sin x}{x}=1$` | Il vaut pour toute la suite de la formule |

**Après avoir ajouté `\displaystyle` dans un tableau, vérifier sa largeur sur téléphone.** Un tableau qui déborde se restructure (une ligne par cas au lieu d'une colonne par cas, § 11.4) ; on ne retire pas `\displaystyle`.

### 10.4 Les autres notations

| Objet | Écriture | À éviter |
|:------|:---------|:---------|
| Intégrale | `\displaystyle\int_{a}^{b}f(x)\,\mathrm{d}x` | `dx` collé, `\int` sans bornes |
| Intervalle | `[a;b]`, `]0;+\infty[` (point-virgule) | `[a,b]` dans une fiche qui utilise `;` : rester cohérent |
| Fraction dans le texte | `\dfrac{a}{b}` | `a/b` |
| Vecteur | `\overrightarrow{AB}` | `\vec{u}` |
| Ensemble | `\mathbb{R}`, `\mathbb{N}^{*}` | `R`, `N*` |
| Combinaisons, arrangements | `C_n^p`, `A_n^p` (notation du manuel marocain) | $\binom{n}{p}$ si le manuel ne l'utilise pas |
| Probabilité conditionnelle | `P_A(B)` | `P(B\mid A)` si le manuel ne l'utilise pas |
| Partie entière | `E(x)` | `\lfloor x\rfloor` |

### 10.5 Vérifier qu'une formule est juste et à sa place

Pour chaque formule de la fiche, trois questions :

1. **Existe-t-elle ?** Domaine respecté (pas de $\ln$ d'un nombre négatif, pas de division par zéro), conditions écrites ($a>0$, $a\neq1$, $u>0$).
2. **Est-elle exacte ?** Recalculée par machine (§ 16.4) : dérivées, primitives, limites, valeurs de tableaux.
3. **Est-elle à sa place ?** La variable de la limite correspond à la variable de l'expression ; la borne de l'intervalle correspond à la valeur de la limite ; le sens de l'inégalité correspond au signe.

---

## 11. Tableaux : signes, variations, tableaux de référence

KaTeX n'a pas `tkz-tab`. La qualité repose sur le bon **squelette** `\begin{array}`, les **macros dédiées** et l'espacement par `\tvstrut` / `\tsstrut`.

### 11.1 Les deux familles de tableaux **[v3]**

| Famille | Exemples | Où | Règle |
|:--------|:---------|:---|:------|
| **Tableaux d'étude** | Tableau de signes, tableau de variations | Résultats et applications | Dès que **signe, sens et valeurs** se lisent ensemble |
| **Tableaux de référence** | Dérivées des fonctions usuelles, primitives usuelles, image d'un intervalle selon la monotonie, synthèse des tirages, triangle de Pascal, notations des événements | **Résultats** | Seulement si ce tableau **existe dans les manuels scolaires** et rend la synthèse plus claire qu'une liste |

**Quota.** **3 tableaux de référence au plus par chapitre**, dans les résultats. Les tableaux d'étude des applications ne comptent pas dans ce quota.

**Placer les tableaux d'étude aux bons endroits.** Dans un chapitre d'étude de fonctions, un tableau de variations accompagne le résultat « signe de $f'$ et sens de variation », l'application d'étude complète et la lecture d'un extremum. Un tableau de signes accompagne la factorisation d'un polynôme. Ne pas en mettre dans un résultat où aucune lecture conjointe n'est demandée.

**Ne pas tabler** quand les colonnes ne servent qu'à aligner du texte, quand une cellule contient une phrase, ou quand le tableau dépasse **7 colonnes de contenu**.

### 11.2 Squelette d'un tableau d'étude

Avec `n` valeurs remarquables, le tableau a **`2n + 3` colonnes de contenu** : deux bornes, `n` valeurs, `n + 1` intervalles.

| `n` | Colonnes de contenu | Préambule |
|:---:|:-------------------:|:----------|
| 0 | 3 | `{\|c\|ccc\|}` |
| 1 | 5 | `{\|c\|ccccc\|}` |
| 2 | 7 | `{\|c\|ccccccc\|}` (maximum) |
| 3 | 9 | trop large : scinder |

- **Ligne de `x`** : bornes et valeurs remarquables, intervalles vides.
- **Ligne de signe** : `\plus`, `\moins` **entre** les valeurs, `\zero` **sur** une racine.
- **Ligne de $f$** : valeurs aux bornes et aux valeurs remarquables, flèches **entre** deux valeurs.

### 11.3 Les macros

| Macro | Rendu | Usage |
|:------|:------|:------|
| `\minf` · `\pinf` | $-\infty$ · $+\infty$ | Bornes |
| `\plus` · `\moins` | **+** vert · **−** rouge | Signes |
| `\zero` | **0** bleu barré | Racine |
| `\dbar` | ‖ rouge | Valeur interdite |
| `\fleup` · `\fledown` | ↗ vert · ↘ rouge | Croissance, décroissance |
| `\tvstrut` · `\tsstrut` | Hauteur 2,6 em · 1,7 em | Ligne de variations · ligne de signes ou ligne à fractions |

### 11.4 Tableaux de référence : modèles **[v3]**

**Dérivées des fonctions de référence** (3 colonnes, intitulés en mots) :

```json
{
  "uid": "deriv-express-outil-18",
  "type": "text",
  "title": "Dérivées des fonctions usuelles",
  "content": "Le tableau donne la dérivée de chaque fonction de référence, sur l'intervalle où elle est dérivable :$$\\begin{array}{|c|c|c|}\\hline f(x)&f'(x)&\\text{Intervalle}\\\\\\hline k&0&\\mathbb{R}\\\\\\hline x^{n}&\\blank{n\\,x^{n-1}}&\\mathbb{R}\\\\\\hline\\tsstrut\\dfrac{1}{x}&-\\dfrac{1}{x^{2}}&]0;+\\infty[\\text{ ou }]-\\infty;0[\\\\\\hline\\tsstrut\\sqrt{x}&\\blank{\\dfrac{1}{2\\sqrt{x}}}&]0;+\\infty[\\\\\\hline\\sin x&\\cos x&\\mathbb{R}\\\\\\hline\\cos x&\\blank{-\\sin x}&\\mathbb{R}\\\\\\hline\\end{array}$$"
}
```

**Tableau trop large : restructurer.** Erreur réelle : le tableau « image d'un intervalle » avec une colonne par sens de variation et des limites en `\displaystyle` dépassait la largeur d'un téléphone. Solution : **une ligne par cas** (intervalle, sens, image), et une phrase pour la règle des bornes exclues.

```json
{
  "uid": "cont-express-outil-10",
  "type": "text",
  "title": "Image d'un intervalle par une fonction strictement monotone",
  "content": "Soit $f$ continue et strictement monotone sur $I$. On lit $f(I)$ aux bornes de $I$ :$$\\begin{array}{|c|c|c|}\\hline I&f&f(I)\\\\\\hline {}[a;b]&\\text{croissante}&[f(a);f(b)]\\\\\\hline {}[a;b]&\\text{décroissante}&\\blank{[f(b);f(a)]}\\\\\\hline ]a;b[&\\text{croissante}&\\left]\\displaystyle\\lim_{x\\to a^{+}}f(x);\\displaystyle\\lim_{x\\to b^{-}}f(x)\\right[\\\\\\hline ]a;b[&\\text{décroissante}&\\blank{\\left]\\displaystyle\\lim_{x\\to b^{-}}f(x);\\displaystyle\\lim_{x\\to a^{+}}f(x)\\right[}\\\\\\hline\\end{array}$$Si une borne est exclue, on prend la limite : $\\displaystyle\\lim_{x\\to b^{-}}f(x)$ au lieu de $f(b)$."
}
```

Les lignes qui commencent par `[` s'écrivent `\\ {}[a;b]` (sinon `[a;b]` est lu comme un espacement de ligne).

### 11.5 Règles d'écriture

| Règle | Pourquoi |
|:------|:---------|
| **Toujours en display** `$$...$$` | En ligne, le tableau est illisible |
| **Jamais `\def\arraystretch{...}`** : il est injecté par l'application | Double définition, échec de KaTeX |
| Autant de cellules que de colonnes, sur **chaque** ligne | Un `&` manquant décale tout, **sans message** |
| `\\` à la fin de **chaque** ligne, y compris la dernière | Sinon, pas de trait |
| `\hline` suivie d'une espace ou de `\\` | `\hlineP` est une commande inconnue |
| `\zero` sur une racine, `\fleup` / `\fledown` pour les flèches | Rendu cohérent ; le linter refuse `\nearrow` |
| **Un** `\tvstrut` par ligne de variations, dans la première cellule | Hauteur suffisante |
| `\tsstrut` sur une ligne qui contient des `\dfrac` | Les fractions ne touchent pas les traits |
| Pas de `$` dans une cellule | Un `array` est déjà en mode maths |
| Pas de `\cline`, `\multicolumn`, `\multirow` | Tout le tableau disparaît |
| Intitulés de colonnes **en mots** (`\text{croissante}`) plutôt qu'en flèches | Une flèche hors ligne de variations fait croire à un tableau de variations |

### 11.6 Trous dans un tableau

Trouer : une **valeur finale**, un **signe** quand la règle vient d'être vue, une **flèche**, une **valeur interdite**, une **ligne d'un tableau de référence**. **Jamais** l'intitulé de ligne, **jamais** `\minf` / `\pinf`, **3 trous au plus**, jamais deux dans la même colonne.

### 11.7 Exemples de tableaux d'étude

**Tableau de variations dans une application** (sept colonnes, trois types de trous) :

```json
{
  "uid": "etude-express-application-02",
  "type": "application",
  "difficulty": 3,
  "content": "\\qst{Soit $f(x)=x^{3}-3x$ sur $\\mathbb{R}$. Dressons le tableau de variations de $f$.}\\par\\smallskip \\textbf{Calcul de la dérivée :}\\par $f'(x)=3x^{2}-3=\\blank{3(x-1)(x+1)}$.\\par Donc $f'$ s'annule en $-1$ et en $1$, et elle est positive à l'extérieur des racines.\\par\\smallskip \\textbf{Valeurs et limites :}\\par $f(-1)=2$ et $f(1)=-2$.\\par $\\displaystyle\\lim_{x\\to-\\infty}f(x)=-\\infty$ et $\\displaystyle\\lim_{x\\to+\\infty}f(x)=+\\infty$.$$\\begin{array}{|c|ccccccc|}\\hline x&\\minf&&-1&&1&&\\pinf\\\\\\hline f'(x)&&\\plus&\\zero&\\blank{\\moins}&\\zero&\\plus&\\\\\\hline f&\\tvstrut\\minf&\\blank{\\fleup}&2&\\fledown&-2&\\fleup&\\pinf\\\\\\hline\\end{array}$$"
}
```

**Valeur interdite** : `\dbar` sur les lignes de $f'$ et de $f$, la ligne de `x` garde la valeur. Au BAC, les limites de part et d'autre d'une valeur interdite se donnent dans la correction **[À vérifier : cellule `\minf\,\dbar\,\pinf`]**.

### 11.8 Dépannage

| Ce que voit l'élève | Cause | Remède |
|:--------------------|:------|:-------|
| Tout le tableau en rouge | `\cline`, `\multicolumn`, `\multirow` | `\hline`, ou deux tableaux |
| `Invalid size`, tableau perdu | Ligne qui commence par `[` | `\\ {}[0;1]` |
| Commande en clair | `\hline` collé à la commande suivante | Une espace après `\hline` |
| Colonnes décalées *(aucun message)* | `&` manquant ou en trop | Le linter compte les cellules |
| Tableau plus large que l'écran | Trop de colonnes, ou limites en `\displaystyle` côte à côte | Une ligne par cas (§ 11.4) |
| Fractions collées aux traits | Pas de `\tsstrut` | Ajouter `\tsstrut` dans la première cellule |

---

## 12. Figures et `src`

### 12.1 Faut-il une figure ?

Une figure apporte ce qu'**aucune phrase ne dit aussi vite** : lecture graphique (asymptote, extremum, signe), construction (tangente), comparaison (courbes réciproques), cas d'un théorème (trois solutions au lieu d'une). Pour tout le reste, une phrase bien écrite vaut mieux. **Interdit** : découper une capture du PDF. Un graphique dans un repère se **redessine en SVG**.

### 12.2 Sur quel bloc la rattacher ?

| Rôle de la figure | Bloc | `media.position` | Visible d'emblée ? |
|:------------------|:-----|:-----------------|:------------------:|
| Support de la **question** | `application` | `top`, `left`, `right`, `float-left`, `float-right` | oui |
| Support de la **réponse** | `text` titré | `bottom` | non, avec le résultat **[À vérifier]** |
| Support de la **correction** | `application` | `bottom` | non |
| **Portrait de savant** de l'introduction principale | `intro` (section sans titre) | `float-right` | oui |

Une introduction **de section** (`intro` en premier bloc) ne porte jamais de figure.

La figure **ne donne pas le résultat**. L'`alt` décrit ce qu'on lit, jamais la réponse. Un énoncé renvoie à la figure par une phrase (« la courbe ci-dessous »), jamais par un numéro.

### 12.3 `src` et champs de `media`

| Forme de `src` | Quand |
|:---------------|:------|
| `/media/<chapitre>/<fichier>.png` | Fichier dans `public/media/` |
| `/data/<classe>/<chapitre>/revisions/figures/<fichier>.svg` | Figure SVG d'une fiche rangée dans `public/data` |
| `https://upload.wikimedia.org/wikipedia/commons/...` | Portraits de savants uniquement |

**Interdits** : chemin local, chemin relatif, `javascript:`. Le fichier doit exister avant la livraison.

| Champ | Règle |
|:------|:------|
| `type` | `"image"` |
| `alt` | Ce qu'on **lit**, jamais la réponse |
| `position` | Jamais `center` |
| `width` | Pourcentage. SVG : largeur du viewBox × 0,1468 (viewBox 400 → 59 %) |
| `caption` | La prose va ici, jamais dans l'image (les polices des SVG n'ont pas d'accents) |

```json
{
  "uid": "cont-express-tvi-outil-03",
  "type": "text",
  "title": "Interprétation graphique de l'existence d'une solution",
  "content": "Soit $f$ continue sur $[a;b]$ avec $f(a)<0<f(b)$. La courbe de $f$ \\blank{coupe l'axe des abscisses} entre $a$ et $b$.",
  "media": {
    "src": "/data/2eme-bac-sc-math/limites-continuite/revisions/figures/continuite-changement-de-signe.svg",
    "type": "image",
    "alt": "Courbe continue allant d'un point sous l'axe des abscisses à un point au-dessus, entre deux abscisses a et b.",
    "position": "bottom",
    "width": "59%",
    "caption": "Entre $a$ et $b$, la courbe passe du côté négatif au côté positif de l'axe."
  }
}
```

---

## 13. Introduction et lexique bilingue

### 13.1 L'introduction : toujours un bloc `intro` **[adapté]**

L'introduction est un bloc **`intro`**, jamais un paragraphe `text` sans titre. Elle est visible, elle rappelle puis annonce. Elle prend deux places, et deux seulement.

**1. L'introduction principale** ouvre la fiche. Elle est seule dans la **première section**, qui a un titre vide (`"title": ""`) : la section n'est alors ni numérotée, ni ajoutée au sommaire.

- **2 à 4 phrases**, 700 caractères au plus : d'où vient la notion, l'idée clé, à quoi elle sert, le point délicat du chapitre.
- Mises en valeur possibles, une fois chacune : `\objectif{}` pour l'idée clé, `\defi{}` pour le point délicat, `\savant{}` pour un mathématicien cité.
- Portrait facultatif dans `media` (`position: "float-right"`, `width: "15%"`, `caption` « Prénom Nom (dates) »). Ne jamais inventer l'URL d'un portrait : la prendre sur Wikimedia Commons ou dans `public/images/`.

```json
{
  "id": "cont-express-intro",
  "category": "course",
  "title": "",
  "blocks": [
    {
      "type": "intro",
      "content": "Une fonction continue ne « saute » pas : on peut tracer sa courbe sans lever le crayon. Cette propriété permet d'\\objectif{affirmer qu'une équation a une solution sans la calculer}. La \\defi{difficulté} est de vérifier toutes les hypothèses avant d'appliquer un théorème."
    }
  ]
}
```

**2. L'introduction de section** est le **premier bloc** de chaque section titrée.

- **1 à 2 phrases**, 350 caractères au plus : ce que la section rappelle et ce qu'elle permet de faire.
- Ni `title`, ni `media`, ni `\blank{}`, ni formule display.
- Elle ne promet que ce que la section contient, avec les mots du programme (§ 14.4).

```json
{
  "type": "intro",
  "content": "Une fonction continue sur un intervalle prend toutes les valeurs comprises entre deux de ses valeurs. Cette section rappelle ce résultat et la façon de l'utiliser."
}
```

**À ne pas faire :**

| À éviter | À écrire |
|:---------|:---------|
| `{ "type": "text", "content": "Cette section rappelle…" }` en tête de section | `{ "type": "intro", "content": "Cette section rappelle…" }` |
| Introduction principale dans une section titrée | Section `"title": ""` placée en `sections[0]` |
| Un bloc `intro` au milieu d'une section | Un `text` titré (résultat) ou rien |
| Une définition, un `\blank{}` ou une formule à compléter dans un `intro` | Un résultat `text` titré juste après |

### 13.2 À quoi sert le lexique

Le lexique est une liste de **points d'appui** français / arabe. Le détecteur de l'application repère chaque `term` (et ses `variants`) dans le texte de la fiche et affiche la traduction. Conséquence directe : **une entrée mal choisie affiche une traduction fausse à chaque endroit où le mot apparaît dans un autre sens.**

| Champ | Obligatoire | Rôle |
|:------|:-----------:|:-----|
| `term` | oui | L'expression détectée dans le texte |
| `arabic` | oui | Sa traduction, avec le terme du manuel marocain |
| `definition` | oui | Une phrase simple : le sens dans le chapitre |
| `category` | non | `concept`, `consigne` ou `connecteur` |
| `variants` | non | Autres **formes de la même expression** (pluriel, conjugaison, graphie) |
| `symbol` | non | Notation stable, antislashs doublés |

**Place.** Clé `lexique` au niveau racine, entre `header` et `sections`.

### 13.3 Composition : 26 entrées au plus **[v3]**

| Catégorie | Part | Contenu |
|:----------|:----:|:--------|
| `concept` | 15 à 20 | Les notions du chapitre et les **mots difficiles** relevés à la lecture d'élève (§ 2.7) : *point de raccord*, *au voisinage de*, *à partir d'un certain rang*, *univers* |
| `consigne` | 4 à 8 | **Toujours** : *Montrer que* (avec *prouver que*, *démontrer que*), *Vérifier que*, *En déduire*, *On admet que*. Selon le chapitre : *Déterminer*, *Calculer*, *Justifier*, *Étudier*, *Résoudre*, *Encadrer*, *Interpréter graphiquement*, *Dresser le tableau de variations*, *Au moins* |
| `connecteur` | 1 à 3 | Seulement des connecteurs **à un seul sens** : *Donc*, *Pour tout*, *Il existe*, *Si et seulement si* |

**Ordre** : concepts dans l'ordre d'apparition dans la fiche, puis consignes, puis connecteurs.

**Le linter avertit au-delà de 26 entrées.** Une fiche courte peut en avoir moins : on n'ajoute jamais un mot pour atteindre un nombre.

### 13.4 La règle d'or : traduire des expressions entières, avec un seul sens **[v3]**

Le détecteur ne comprend pas le contexte. Il faut donc que chaque `term` et chaque variante **ne puisse avoir qu'un sens** dans la fiche.

**Les cinq interdits du lexique**

| Interdit | Erreur réelle | Ce qui s'affichait | Correction |
|:---------|:--------------|:-------------------|:-----------|
| **Un morceau d'expression en variante** | Variante `suite` pour *Suite numérique* | « et ainsi de **suite** » traduit par متتالية عددية | Variantes = formes de l'expression entière : `suites numériques` |
| **Un mot à plusieurs sens** | *Soit* = ليكن | « **Soit** deux rouges, **soit** deux noirs » (= ou bien… ou bien) traduit par ليكن | Retirer *Soit* et *Comme* du lexique |
| **Une expression figée où le sens change** | Variante `réciproque` pour *Fonction réciproque* | « La **réciproque** est fausse » (العكس) traduit par الدالة العكسية | Retirer la variante |
| **Deux sens dans une seule entrée** | *Admet* = « يقبل ؛ نقبل أن » | Deux traductions mêlées à chaque occurrence | Deux entrées : *Admet* = تقبل ; *On admet que* = نقبل أن |
| **Une traduction mot à mot** | *Terme dominant* = الحد المهيمن | Expression inconnue des élèves, et hors programme | *Terme de plus haut degré* = الحد الأعلى درجة |
| **Un calque phonétique inutile** | *Logarithme* = اللوغاريتم, *Népérien* = النيبيري | Aucune aide réelle à la compréhension | Ne pas inclure ; réserver le lexique aux vrais obstacles FR → AR (*admet*, *transforme*, *différence*, *simplifier*, *quotient*, *produit*…) |

Autres cas réels corrigés : variante `indépendants` (« tirs **indépendants** » traduit par حدثان مستقلان), *Comme* (« admet l'axe **comme** asymptote » traduit par بما أن), *Remise* (une entrée pour deux idées opposées : *Avec remise* = بإحلال, *Sans remise* = بدون إحلال), variante `concave` pour *Concavité* (un adjectif traduit par un nom).

**Expressions figées à surveiller** (le linter les cherche) : *par la suite*, *ainsi de suite*, *à la suite*, *tout de suite*, *ainsi que*, *la réciproque est (fausse | vraie)*, *comme asymptote*, *soit… soit*, *, soit* (au sens de « c'est-à-dire »).

### 13.5 Choisir la traduction arabe **[v3]**

1. **Le terme du manuel marocain en arabe** (collège et tronc commun), celui que l'élève a appris : الاتصال, مبرهنة القيم الوسيطية, تقابل, الدالة العكسية, متتالية هندسية, أساس, رئيسي, تأليفة, ترتيبة, كون الإمكانيات, الأمل الرياضي, المغايرة.
2. **L'expression entière**, pas la juxtaposition des mots : *Tirage successif* = سحب بالتتابع, *Probabilité conditionnelle* = الاحتمال الشرطي, *À partir d'un certain rang* = ابتداء من رتبة معينة, *Dresser le tableau de variations* = ضع جدول تغيرات الدالة.
3. **Le bon genre et la bonne forme** : *Admet* (une fonction, une équation) = تقبل.
4. **S'il n'existe pas de terme officiel**, traduire **le sens** par une courte expression, et marquer l'entrée **[À valider]** dans le compte rendu : *Point de raccord* = نقطة تغيّر صيغة الدالة.
5. **Si l'expression française n'est pas celle du programme**, changer d'abord l'expression dans la fiche (§ 14.4), puis la traduire : *croissances comparées* devient *limites fondamentales* = النهايات الاعتيادية.

Les traductions restent **à faire valider** par un enseignant du programme visé : le vocabulaire varie selon le pays et le cycle.

### 13.6 Écrire la définition

- **Une phrase simple** (deux au plus, 170 caractères au plus) qui dit **le sens dans le chapitre**, avec une image concrète si possible : « Un tirage simultané : on tire les objets en même temps, d'un seul coup : l'ordre ne compte pas. »
- Pour une consigne : ce que la consigne **demande de faire** (« Consigne qui demande d'utiliser le résultat de la question précédente. »).
- **Jamais la réponse d'un trou.** Si un mot est la réponse d'un `\blank{}` de la fiche (*majorée*, *convergente*, *asymptote*, *strictement croissante*), il ne va pas dans le lexique.
- Aucun `\blank{}`.

### 13.7 Procédure de construction

```
1. Partir des trois listes du § 2.7.
2. Pour chaque mot candidat :
   a. Est-il présent dans le texte de la fiche ?                 non → l'écarter (sauf les quatre consignes de base)
   b. Est-il la réponse d'un trou ?                               oui → l'écarter
   c. A-t-il un seul sens partout où il apparaît dans la fiche ?  non → choisir l'expression entière, ou l'écarter
   d. Est-il contenu dans une expression figée (§ 13.4) ?         oui → l'écarter ou retirer la variante
3. Variantes : seulement des formes de la même expression (pluriel, conjugaison, « montrons que » pour « Montrer que »).
4. Traduction : § 13.5, en partant du dictionnaire de l'annexe B.
5. Ordre : concepts, consignes, connecteurs. 26 au plus.
6. Relire chaque occurrence surlignée dans la fiche : la traduction convient-elle à cet endroit précis ?
```

L'étape 6 se fait avec la liste des occurrences : pour chaque entrée, chaque endroit où le détecteur la trouvera, avec trente caractères de contexte. Une seule occurrence où le sens change suffit à retirer l'entrée ou la variante.

### 13.8 Exemple

```json
{
  "lexique": [
    {
      "term": "Continuité",
      "arabic": "الاتصال",
      "category": "concept",
      "definition": "Une fonction est continue en un point quand sa limite en ce point est égale à sa valeur : sa courbe n'a ni trou ni saut.",
      "variants": ["continuité en un point", "continuité sur un intervalle"]
    },
    {
      "term": "Point de raccord",
      "arabic": "نقطة تغيّر صيغة الدالة",
      "category": "concept",
      "definition": "Pour une fonction définie par deux expressions, point où l'on passe de l'une à l'autre. On l'étudie à part.",
      "variants": ["points de raccord"]
    },
    {
      "term": "Théorème des valeurs intermédiaires",
      "arabic": "مبرهنة القيم الوسيطية",
      "category": "concept",
      "definition": "Théorème qui assure qu'une fonction continue sur $[a;b]$ prend toutes les valeurs comprises entre $f(a)$ et $f(b)$.",
      "variants": ["TVI"]
    },
    {
      "term": "Admet",
      "arabic": "تقبل",
      "category": "concept",
      "definition": "« $f$ admet une limite » : la limite existe. « L'équation admet une solution » : elle a au moins une solution.",
      "variants": ["admettent"]
    },
    {
      "term": "On admet que",
      "arabic": "نقبل أن",
      "category": "consigne",
      "definition": "On utilise ce résultat sans le démontrer : il devient une donnée de l'exercice.",
      "variants": ["admettons que"]
    },
    {
      "term": "Montrer que",
      "arabic": "بيّن أن ؛ برهن أن",
      "category": "consigne",
      "definition": "Consigne qui demande une justification complète, pas seulement un résultat.",
      "variants": ["montrons que", "démontrer que", "prouver que", "prouvons que"]
    },
    {
      "term": "Donc",
      "arabic": "إذن",
      "category": "connecteur",
      "definition": "Connecteur qui annonce la conséquence logique de ce qui précède.",
      "variants": ["par conséquent"]
    }
  ]
}
```

Remarquer ce qui **n'y est pas** : pas de variante `continue` (réponse d'un trou), pas de variante `ainsi` pour *Donc* (« ainsi que »), pas d'entrée *Soit* ni *Comme*.

### 13.8 Traduction arabe des titres de section (`titleAr`) **[v3]**

Chaque section titrée peut porter un champ facultatif **`titleAr`** (ainsi que `header.titleAr` pour le titre du chapitre). Lorsque `titleAr` est renseigné, le moteur de rendu affiche automatiquement un bandeau de titre compact et bilingue :

- **À gauche** (`dir="ltr"`) : la lettre de section générée (`A.`, `B.`, `C.`…) suivie du titre français `title`.
- **De l'autre côté, à droite** (`dir="rtl" lang="ar"`) : la traduction arabe `titleAr`, alignée sur le bord droit. Sur écran étroit (mobile), si les deux titres ne tiennent pas sur une seule ligne, la traduction arabe passe proprement sur une seconde ligne alignée à droite.
- **Formules mathématiques inline** : les notations LaTeX (`$\\ln$`, `$e$`, `$\\mathbb{R}$`, `$f(x)$`…) s'écrivent directement dans `titleAr` entre `$...$` avec échappement JSON standard (`\\\\`). Le CSS isole automatiquement chaque formule KaTeX en direction LTR (`direction: ltr; unicode-bidi: isolate;`) pour éviter toute inversion des symboles.

**Règles de rédaction pour `titleAr` :**

1. **Terminologie officielle du programme marocain** (manuels arabophones de 2BAC Sciences) : préférer *مجموعة التعريف* (domaine de définition), *الخاصيات الجبرية* (propriétés algébriques), *النهايات الاعتيادية* (limites usuelles / fondamentales), *القراءة المبيانية* (lecture graphique), *المشتقات والدوال الأصلية* (dérivées et primitives).
2. **Concision et symétrie visuelle** : viser un titre arabe de longueur comparable au titre français afin que les deux côtés tiennent idéalement sur une même ligne sur ordinateur.
3. **Aucune numérotation manuelle** dans `titleAr` (pas de `أ.`, `1.`, `I-`) : la lettre est portée côté français uniquement.
4. **Ne jamais ajouter de `titleAr` sur la section d'introduction principale** (`sections[0]` dont `"title": ""`), puisqu'elle ne possède pas d'en-tête de section.

**Exemple de référence — Chapitre *Fonctions logarithmes* (2BAC Sc. Exp.) :**

| `id` | `title` (français) | `titleAr` (arabe) |
|:-----|:-------------------|:------------------|
| `header` | `Fonctions logarithmes` | `الدوال اللوغاريتمية` |
| `definition_et_domaine` | `Définition et domaine du logarithme népérien` | `تعريف الدالة اللوغاريتمية النيبيرية ومجموعة تعريفها` |
| `proprietes_algebriques` | `Propriétés algébriques de $\\ln$` | `الخاصيات الجبرية للدالة $\\ln$` |
| `limites_et_croissance` | `Limites et croissance comparée` | `النهايات الاعتيادية ومقارنة النمو` |
| `nombre_e_et_courbe` | `Nombre $e$ et lecture graphique de $\\ln$` | `العدد $e$ والقراءة المبيانية للدالة $\\ln$` |
| `derivees_et_primitives` | `Dérivées et primitives avec logarithme` | `المشتقات والدوال الأصلية للدالة اللوغاريتمية` |
| `autres_logarithmes` | `Autres fonctions logarithmes` | `دوال لوغاريتمية أخرى` |

---

## 14. Style, vocabulaire, budgets, interdits

### 14.1 Le lecteur réel

Un élève marocain de 2BAC. Le texte est en français, mais **le français n'est pas sa langue maternelle** : il découvre le vocabulaire mathématique français en même temps que la notion.

1. **Une idée par phrase.** Deux idées liées par « dont », « lequel », « ce qui » : couper en deux.
2. **Toujours le même mot pour la même chose.** Ne pas alterner *racine* et *solution*, *courbe* et *tracé*.
3. **Aucune tournure littéraire.** Pas d'inversion, pas de subjonctif recherché.

> **Test simple.** Si un élève doit relire la phrase parce que la phrase est difficile (et non les maths), elle est à réécrire.

### 14.2 Phrases et mots

| À faire | À éviter |
|:--------|:---------|
| Phrases de 15 à 20 mots au plus | Phrases à trois virgules |
| Mots du quotidien : « on divise », « cela donne » | « Il convient de procéder à la division » |
| Connecteurs simples : *puisque, donc, ainsi, d'où* | `$\Rightarrow$` pour dire *donc* dans une phrase |
| « Comme $f$ est continue » | « En vertu de la continuité de $f$ » |
| « Pour trouver » | « Afin d'être en mesure de déterminer » |

**Les tics à bannir** : « Nous allons maintenant voir que… », « Il est important de noter que », « Comme on peut le voir », « En effet » répété, « bref », « en gros », « du coup ».

**Registre du BAC marocain** : *Montrer que*, *Vérifier que*, *En déduire que*, *Déterminer*, *Calculer*. Connecteurs de corrigé : *On calcule…*, *Or…*, *Donc…*, *D'où…*, *On en déduit que…*.

### 14.3 Choisir les mots **[v3]**

- **Le mot du manuel**, pas un synonyme savant : *strictement croissante*, *admet une solution*, *dresser le tableau de variations*.
- **Le mot précis** : *encadrer* (et non « coincer »), *tend vers* (et non « va vers »).
- **Un mot clé = une notion** dans toute la fiche, et dans le lexique.
- **Expressions figées** à éviter quand un mot du lexique y apparaît dans un autre sens : écrire « et le dernier en a $n_p$ » plutôt que « et ainsi de suite ».

### 14.4 Vocabulaire hors programme marocain **[v3]**

| Hors programme ou mal choisi | Écrire à la place |
|:-----------------------------|:------------------|
| croissances comparées | limites fondamentales (exponentielle), limites usuelles (logarithme) |
| terme dominant | terme de plus haut degré |
| règle de L'Hôpital | taux d'accroissement et nombre dérivé |
| développement limité, équivalents $\sim$ | limites fondamentales, factorisation |
| $\arctan$, $\arcsin$, $\arccos$ | cercle trigonométrique et signes de $\cos$ et $\sin$ |
| `\vec{u}` | `\overrightarrow{u}` |

Le linter signale les quatre premiers. Compléter cette liste quand un mot inconnu du programme est repéré.

### 14.5 Les interdits, rassemblés

| Interdit | À la place |
|:---------|:-----------|
| `\def\arraystretch{...}` | Rien ; `\tvstrut` / `\tsstrut` |
| `\vec{u}` | `\overrightarrow{u}` |
| Le tiret long `—` | `,` `;` `:` ou reformulation |
| `\checkmark`, `✓` | « vérifié » |
| `Étape 1 :`, `Conclusion :`, `D.A.`, `D.E.` | Connecteurs naturels |
| « Question : », « Réponse : », « Correction : » | Rien |
| `\enumerate{...}`, `\itemize{...}` | `\begin{enumerate}...\end{enumerate}` |
| `\mathqst{}` | Rien : c'était l'écriture des titres-questions, abandonnée (§ 5) |
| `\blank{}` dans un titre, un `cela_permet_de`, un `intro`, une définition de lexique | Texte normal |
| Un `text` sans titre pour ouvrir la fiche ou une section | Un bloc `intro` (§ 13.1) |
| `\textbf{}` dans un résultat | Le trou porte l'emphase |
| `\cline`, `\multicolumn`, `\multirow` | `\hline`, ou deux tableaux |
| Limite sans indice, limite écrite avec une flèche | § 10.1, § 10.2 |
| `\displaystyle` dans un titre | Formule en petit format |
| « Cela permet de » après une définition ou une méthode | § 8.1 |
| Types `example`, `definition`, `theorem`, `warning`… | `intro`, `text`, `cela_permet_de`, `application` |
| Commentaires, virgules finales, Markdown dans le JSON | JSON pur |

### 14.6 Budgets de longueur

Mesurés sur la chaîne `content`, **commandes comprises**.

| Bloc | Budget |
|:-----|-------:|
| Introduction principale (`intro`) | 700 caractères |
| Introduction de section (`intro`) | 350 caractères |
| Résultat (`text` titré) | 600 caractères |
| Résultat de type méthode | 500 caractères, 5 étapes de 22 mots au plus |
| Phrase de `cela_permet_de` | 110 caractères |
| `application` | 900 caractères |
| Titre de résultat | 6 à 15 mots |
| Définition de lexique | 170 caractères |

Un bloc qui dépasse est presque toujours **deux blocs** : couper avant d'élaguer. Pour gagner de la place sans perdre de sens : raccourcir l'introduction, sortir une remarque en `\par`, remplacer une colonne de tableau par une phrase.

### 14.7 Le laïus recopié

Deux blocs ne partagent jamais une phrase de plus de **dix mots**. Une amorce d'aide est propre à l'exercice, ou supprimée. Cela vaut aussi pour les « Cela permet de ».

---

## 15. JSON, LaTeX et macros

### 15.1 L'échappement

Fichier en **UTF-8**. Chaque antislash LaTeX est **doublé** dans la chaîne JSON.

| LaTeX voulu | Dans le JSON | Sans doublement |
|:------------|:-------------|:----------------|
| `\blank{x}` | `\\blank{x}` | `\b` = retour arrière |
| `\frac{a}{b}` | `\\frac{a}{b}` | `\f` = saut de page |
| `\textbf{mot}` | `\\textbf{mot}` | `\t` = tabulation |
| `\neq`, `\nu` | `\\neq`, `\\nu` | `\n` = saut de ligne |
| `\rightarrow` | `\\rightarrow` | `\r` = retour chariot |
| saut de ligne `\\` | `\\\\` | un seul antislash |

**Conseil pratique.** Générer le JSON par un script (par exemple JavaScript avec ``String.raw`…` `` puis `JSON.stringify`) plutôt qu'à la main : l'échappement devient automatique et les corrections se rejouent.

### 15.2 Modes mathématiques

| Mode | Écriture | Usage |
|:-----|:---------|:------|
| En ligne | `$...$` | Variable, formule courte ; `\displaystyle` devant `\lim`, `\int`, `\sum` |
| Display | `$$...$$` | Formule centrale, tableau |
| Calcul en chaîne | `\begin{align*}...&=...\\&=...\end{align*}` | `&` avant chaque `=`, sans dollars autour |
| Résultat | `\boxed{...}` | Un résultat central au plus |

- `\par` sépare deux paragraphes ; `\\` sépare deux lignes d'un environnement.
- `\textbf{}` à l'intérieur de `$...$` casse la formule ; `$...$` à l'intérieur de `\text{}` aussi.
- Le contenu reste en **LTR**, même quand l'interface passe en arabe.

### 15.3 Listes

- `\begin{enumerate}` quand l'ordre compte (étapes, sous-questions) ; `\begin{itemize}` pour **trois cas ou plus** sans ordre.
- Une phrase d'introduction terminée par « : », puis `\par\smallskip`, puis la liste (§ 6.3).
- Deux niveaux au plus. Les marqueurs sont automatiques : ne pas écrire `\item (a)`.

### 15.4 Macros utiles

| Famille | Macros |
|:--------|:-------|
| Ensembles | `\R`, `\N`, `\Z`, `\Q`, `\C`, `\Nstar`, `\Rplus`, `\Rplusstar` |
| Intervalles | `\interval{a}{b}`, `\intervaloo{a}{b}`, `\intervalco{a}{b}`, `\intervaloc{a}{b}` |
| Analyse | `\limn`, `\limx{a}`, `\limpinf`, `\limminf`, `\pinf`, `\minf`, `\intab{a}{b}`, `\d` |
| Probabilités | `\Proba{A}`, `\ProbaC{B}{A}`, `\Esper{X}`, `\Var{X}`, `\Bin{n}{p}` |
| Vecteurs | `\overrightarrow{AB}`, `\coord{x}{y}`, `\Oij` |
| Tableaux | `\plus`, `\moins`, `\zero`, `\dbar`, `\fleup`, `\fledown`, `\tvstrut`, `\tsstrut` |

Les macros du projet sont facultatives ; si on en choisit, rester cohérent dans toute la fiche. Les couleurs sont inutiles dans Express.

---

## 16. Les trois relectures et les contrôles outillés **[v3]**

Un JSON valide n'est pas une bonne fiche, et une fiche sans avertissement du linter n'est pas forcément juste. Les trois relectures sont **obligatoires**, dans cet ordre, puis viennent les outils.

### 16.1 Les trois relectures

**Relecture 1 : la langue.** Lire chaque texte comme un élève de 2BAC dont le français est la langue seconde.

- [ ] Chaque phrase tient en 20 mots, porte une idée, sans tournure littéraire.
- [ ] Le même mot désigne toujours la même chose ; c'est le mot du manuel.
- [ ] Chaque paragraphe de résultat se comprend **sans son titre** (§ 6.1).
- [ ] Les idées sont séparées : `\par` pour deux, puces pour trois ou plus (§ 6.2).
- [ ] Aucun mot hors programme (§ 14.4), aucun tic (§ 14.2).
- [ ] Chaque phrase de « Cela permet de » a son mot clé en gras.
- [ ] Chaque entrée du lexique : traduction du manuel marocain, expression entière, un seul sens à **chaque** occurrence (§ 13.4, § 13.7).

**Relecture 2 : la didactique.** Lire comme un professeur qui prépare ses élèves au BAC.

- [ ] Les titres seuls se lisent comme le sommaire d'un manuel (§ 5.5).
- [ ] Les trous portent sur l'essentiel (§ 7.3) ; le double relu ne révèle aucune fuite (§ 7.6).
- [ ] « Cela permet de » : seulement après les propositions ; situations générales, alignées sur les « Capacités attendues », sans exemple, sans renvoi en avant (§ 8).
- [ ] Chaque application exerce le résultat qui la précède, n'utilise que ce qui est déjà vu, a au moins un trou de raisonnement, et la difficulté monte (§ 9).
- [ ] Les exemples retenus sont typiques du BAC ; les tableaux d'étude sont aux bons endroits ; 3 tableaux de référence au plus (§ 11).

**Relecture 3 : la cohérence objective.** Lire comme un correcteur qui cherche l'erreur.

- [ ] **Fidélité** : chaque exemple de la source est utilisé ou son absence est justifiée ; aucune donnée inventée.
- [ ] **Exactitude** : chaque valeur numérique recalculée par machine (§ 16.4) ; chaque hypothèse présente ; chaque coquille du manuel corrigée et notée.
- [ ] **Notations** : limites complètes, `\displaystyle` en ligne, aucune limite écrite avec une flèche, formules à leur place (§ 10).
- [ ] **Enchaînement** : titre → paragraphe → « Cela permet de » → application parlent de la même chose.
- [ ] **Progression** : aucune notion d'un chapitre suivant (§ 2.5).
- [ ] **Lexique** : chaque entrée présente dans la fiche, aucune réponse de trou.

### 16.2 `lint_express.mjs` (version 2)

Script sans dépendance (Node 18 ou plus), fourni avec ce guide. **[À fournir]** Il n'est pas dans ce dépôt : pour une fiche au format actuel, utiliser `node scripts/check-revision.mjs <fiche.json>`, puis appliquer le reste de cette grille à la main. **Objectif : 0 erreur et 0 avertissement.** Un avertissement accepté en connaissance de cause se justifie dans le compte rendu.

```bash
node lint_express.mjs public/fiche_continuite_express.json
```

| Famille | Ce qu'il vérifie |
|:--------|:-----------------|
| **Structure** | `header` complet, `id` et `uid` uniques, `category: "course"`, types `intro`, `text`, `cela_permet_de`, `application` ; introduction principale et introductions de section en `intro` |
| **Titres** | Un nom ou un infinitif, jamais une question ; pas de numérotation, 2 à 7 mots, pas de `\displaystyle` ni de `\mathqst{}` |
| **Trous** | 1 à 3 par résultat, 2 à 5 par application, aucun trou vide, aucun dans un titre, une compétence ou un `intro` ; **test du double relu** dans les résultats |
| **Notations** | **Erreur** pour une limite sans « variable `\to` valeur » ; avertissement pour `\lim`, `\int`, `\sum` en ligne sans `\displaystyle` (cellules de tableau comprises) et pour une limite écrite avec une flèche |
| **Paragraphes** | Début par un renvoi au titre (« Ces… », « Il… ») ou par une formule ; trois cas « Si… » à la suite ; quatre phrases dans un même paragraphe ; listes de moins de 3 puces ; liste sans `\par\smallskip` ou sans introduction terminée par « : » |
| **Cela permet de** | 2 à 4 phrases, infinitif, majuscule, `;` puis `.`, 110 caractères ; **pas après un titre de définition** ; au moins un `\textbf{}` ; pas d'exemple explicite (« par exemple », « comme $… ») |
| **Vocabulaire** | Expressions hors programme (croissances comparées, terme dominant, L'Hôpital, développement limité) |
| **Tableaux** | Cellules par ligne, pas de `$`, de `\cline`, de ligne commençant par `[`, de `\hlineP`, de trou sur un intitulé ou une borne, 7 colonnes au plus, `\tvstrut` sur les lignes à flèches |
| **LaTeX** | Antislash non doublé, `\def\arraystretch`, `\vec`, tiret long, coches, accolades, environnements, `$` pair |
| **Médias** | `src` absolu, pas de `center`, `alt` présent |
| **Lexique** | Champs obligatoires, doublons, **26 entrées au plus** ; mot à plusieurs sens ; variante qui est un morceau du terme ; morceau contenu dans une autre entrée ; mot pris dans une expression figée où le sens change ; connecteur employé au milieu d'une phrase ; réponse d'un trou ; mot absent de la fiche ; définition trop longue |

**Ce qu'il ne fait pas** : compiler les formules, juger les mathématiques, mesurer le rendu, juger la qualité d'une traduction.

### 16.3 Formules et rendu

```bash
node tmp/check-math-katex.mjs public/fiche_continuite_express.json   # chaque formule compile
node tmp/audit-revision.mjs public/fiche_continuite_express.json     # budgets, laïus recopié
```

**[À fournir]** Ces deux scripts ne sont pas encore dans ce dépôt. `npm run audit` contrôle les manifestes, les difficultés et les récompenses, pas les formules d'une fiche : vérifier les formules dans l'aperçu.

Puis un **aperçu à la largeur d'un téléphone** (environ 440 px) : aucun tableau ne déborde, aucune commande n'apparaît en clair, les puces et les `\par` découpent bien les idées.

### 16.4 Refaire les calculs par machine

Chaque valeur numérique se **recalcule par un programme** (calcul formel pour l'analyse, énumération pour le dénombrement), jamais seulement de tête : dérivées, primitives, limites, valeurs de tableaux, cardinaux, probabilités, espérances, variances. Une erreur de calcul dans un corrigé est l'erreur la plus coûteuse : l'élève l'apprend.

### 16.5 Checklist finale

**Contenu**

- [ ] Analyse du § 2 faite : carte de la source, natures, capacités, progression, coquilles, vocabulaire.
- [ ] Rien d'inventé ; exemples de la source devenus applications ; propositions sans exemple signalées.
- [ ] Chaque correction d'application en **2 à 5** `\etape{…}` ; titres à l'infinitif, sans formule ; chaque étape compréhensible sans son titre ; dernière étape = conclusion (§ 9.5).
- [ ] Titres de manuel (§ 5), à l'infinitif pour les méthodes ; paragraphes autonomes ; idées séparées.
- [ ] « Cela permet de » seulement après les propositions, généraux, en gras, sans renvoi en avant.
- [ ] Applications typiques, difficulté croissante, au moins un trou de raisonnement chacune.
- [ ] Lexique de 26 entrées au plus, expressions entières, traductions du manuel marocain.

**Technique**

- [ ] JSON valide ; linter à 0 erreur et 0 avertissement ; KaTeX sans erreur.
- [ ] Tableaux corrects et lisibles sur téléphone ; 3 tableaux de référence au plus.
- [ ] Calculs refaits par machine.
- [ ] Médias existants, sur le bon bloc, `alt` et `caption` sans la réponse.

---

## 17. Livrer et rendre compte **[v3]**

### 17.1 Livrer

- Déposer le JSON dans le dossier demandé. **Ne pas écraser** une fiche existante sans demande explicite.
- Ne modifier ni le catalogue, ni les composants, ni les traductions de l'interface, sauf demande.

### 17.2 Le compte rendu

Le compte rendu est **court** et dit ce que l'utilisateur doit savoir pour faire confiance à la fiche.

```
Fiche : <fichier> · linter : 0 erreur, 0 avertissement · KaTeX : <n> formules, 0 erreur.

Contenu : <n> sections, <n> résultats, <n> applications, <n> tableaux de référence, lexique de <n> mots.

Choix faits :
- « Cela permet de » après les <n> propositions ; aucun après les définitions et méthodes.
- Tableaux : <lesquels et pourquoi>.

Écarts à la source :
- Coquilles corrigées : <liste précise, valeur du manuel → valeur juste>.
- Omissions volontaires : <notion, raison>.
- Propositions sans exemple dans la source : <liste> (exercice proposé, non inséré).

À valider :
- Traductions sans terme officiel : <liste>.
- Points [À vérifier] rencontrés : <liste>.

Question ouverte (une seule, si nécessaire) : <question>.
```

---

## 18. Arbitrages, points à vérifier

### 18.1 Arbitrages

| Sujet | Décision |
|:------|:---------|
| Où placer `\blank{}` | Résultats **et** applications. Interdits dans titres, compétences, `intro`, lexique |
| `\def\arraystretch` | **Jamais** : injecté par l'application ; `\tvstrut` / `\tsstrut` |
| Commande d'énoncé | `\qst{}` |
| `\textbf{}` | Interdit dans un résultat ; **obligatoire** dans « Cela permet de » **[v3]** ; admis pour étiqueter les étapes d'une correction |
| Formule display | Admise dans un résultat titré, interdite dans un `intro` |
| Flèches et signes de tableau | Macros dédiées |
| Colonnes d'un tableau d'étude | `2n + 3` |
| « Cela permet de » | **[v3]** Seulement après une proposition, un théorème ou une formule |
| Tableaux dans les résultats | **[v3]** Tableaux de référence admis, 3 au plus par chapitre |
| Taille du lexique | **[v3]** 26 entrées au plus (la v2 disait 6 à 12) |
| Connecteurs du lexique | **[v3]** Seulement ceux à un seul sens (*Donc*, *Pour tout*, *Il existe*, *Si et seulement si*) |
| `\displaystyle` | **[v3]** Obligatoire en ligne devant `\lim`, `\int`, `\sum` ; interdit dans les titres |
| Introduction | **Toujours `intro`** : introduction principale (section sans titre) et premier bloc de chaque section ; portrait de savant facultatif, sur l'introduction principale seulement |
| Titres « Peut-on… ? » | Évités : question fermée |
| Nombre de trous | 1 à 3 par résultat, 2 à 5 par application |

### 18.2 Points à vérifier dans l'application

1. **Hauteur des tableaux** sans `\def\arraystretch` : `\tvstrut` / `\tsstrut` suffisent-ils ?
2. **Média sur un `text` titré** : apparaît-il dans le panneau masqué ?
3. **`\textbf{}` contenant une formule** dans une étiquette de correction : rendu correct ?
4. ~~**Bloc `intro`** dans une fiche Express : accepté ?~~ Oui : le moteur rend `intro` dans toutes les fiches.
5. **Cellule `\minf\,\dbar\,\pinf`** : rendu des limites autour d'une valeur interdite.
6. **Détecteur du lexique** : préfère-t-il l'expression la plus longue quand deux entrées se recouvrent (*Tangente* et *Demi-tangente*, *Admet* et *On admet que*) ? Détecte-t-il un mot placé dans un `\blank{}` ou dans un `\text{}` de formule ?

---

## A. Consigne réutilisable

> À partir du chapitre fourni, crée une fiche JSON de **Révision Express** en suivant `doc/guides/GUIDE_REVISION_EXPRESS.md`.
>
> **Analyse d'abord (§ 2)** : lis la source trois fois, dresse la carte des énoncés (définition, proposition, méthode, remarque, exemple), relie les « Capacités attendues » aux propositions, situe le chapitre dans la progression, recalcule chaque valeur et relève les coquilles, puis le vocabulaire difficile, les consignes et les mots hors programme.
>
> **Plan (§ 3)**, puis **écriture** : introduction principale et introductions de section en bloc `intro` ; titres de manuel, à l'infinitif pour les méthodes, jamais en questions (§ 5) ; paragraphes compréhensibles sans le titre, une idée par ligne, puces pour trois cas ou plus ; 1 à 3 trous par résultat, sans fuite ; « Cela permet de » **seulement après les propositions**, en situations d'exercice générales, avec un mot clé en gras, sans exemple ni renvoi à un chapitre non étudié ; chaque exemple de la source devient une application typique, sans donnée inventée, avec un trou de raisonnement ; limites toujours complètes et en `\displaystyle` dans le texte ; tableaux d'étude aux bons endroits, 3 tableaux de référence au plus ; lexique de 26 entrées au plus, expressions entières à un seul sens, traduites avec les termes des manuels marocains.
>
> **Contrôle** : trois relectures (langue, didactique, cohérence), `lint_express.mjs` à 0 erreur et 0 avertissement, formules KaTeX, aperçu sur téléphone, calculs refaits par machine.
>
> **Compte rendu (§ 17)** : coquilles corrigées, omissions, propositions sans exemple, traductions à valider, une question ouverte au plus.

---

## B. Dictionnaire bilingue de référence **[v3]**

Ce dictionnaire rassemble les entrées validées pendant la production des sept fiches. Il sert de **point de départ** : chaque fiche n'en garde que les mots présents dans son texte, et la procédure du § 13.7 s'applique toujours (présence, trous, sens unique). Les variantes listées sont des formes de la même expression. Les entrées marquées **[À valider]** n'ont pas de terme officiel connu : leur traduction donne le sens.

**À ne pas mettre dans un lexique** : *Soit* (aussi « soit… soit », « c'est-à-dire »), *Comme* (aussi « en tant que »), *Ainsi* (aussi « ainsi que », « ainsi de suite »), *Suite* seul (aussi « par la suite »), *Réciproque* seul (aussi « la réciproque d'un théorème », العكس), *Croissances comparées* et *Terme dominant* (hors programme).

### B.1 Vocabulaire commun aux fonctions

| Terme | Arabe | Variantes admises | Définition pour l'élève |
|:------|:------|:------------------|:------------------------|
| **Intervalle** | مجال | `intervalles` | Ensemble de tous les réels compris entre deux bornes, par exemple $[a;b]$ ou $]0;+\infty[$. |
| **Segment** | قطعة | `segments` | Intervalle fermé et borné, de la forme $[a;b]$ : il contient ses deux bornes. |
| **Ensemble de définition** | مجموعة التعريف | `domaine de définition` | Ensemble des réels $x$ pour lesquels $f(x)$ existe. On le cherche avant tout calcul. |
| **Limite** | نهاية | · | Valeur dont $f(x)$ se rapproche quand $x$ se rapproche d'un réel ou de l'infini. |
| **Au voisinage de** | بجوار | · | Pour les $x$ très proches d'un point donné, d'un côté ou des deux côtés de ce point. |
| **Forme indéterminée** | شكل غير محدد | `formes indéterminées` | Limite où les règles de calcul ne concluent pas, comme $+\infty-\infty$ : il faut d'abord transformer l'écriture. |
| **Limites fondamentales** **[À valider]** | النهايات الاعتيادية | `limites usuelles`, `limite usuelle` | Limites de référence à connaître par cœur ; on s'y ramène pour lever une forme indéterminée. |
| **Terme de plus haut degré** **[À valider]** | الحد الأعلى درجة | `termes de plus haut degré` | Dans une somme de puissances de $n$ ou de $x$, le terme qui a le plus grand exposant : il impose la limite. |
| **Encadrement** | تأطير | `encadrements` | Écriture $a\le x\le b$ qui place une quantité entre deux nombres connus. |
| **Image** | صورة | `image d’un intervalle`, `image d'un intervalle` | L'image de $x$ par $f$ est le nombre $f(x)$. L'image d'un intervalle $I$ est l'ensemble $f(I)$ des valeurs prises sur $I$. |
| **Antécédent** | سابق | `antécédents` | Un antécédent de $y$ est un réel $x$ tel que $f(x)=y$. |
| **Admet** | تقبل | `admettent` | « $f$ admet une limite » : la limite existe. « L'équation admet une solution » : elle a au moins une solution. |
| **Composée** | مركب دالتين | `composition` | La composée $g\circ f$ applique d'abord $f$, puis $g$ : $(g\circ f)(x)=g\big(f(x)\big)$. |
| **Fonction réciproque** | الدالة العكسية | `fonctions réciproques` | Fonction $f^{-1}$ qui fait le chemin inverse de $f$ : si $y=f(x)$, alors $x=f^{-1}(y)$. |
| **Strictement croissante** | تزايدية قطعا | · | Une fonction strictement croissante conserve l'ordre strict : si $a<b$, alors $f(a)<f(b)$. |
| **Tableau de variations** | جدول التغيرات | · | Tableau qui résume le signe de $f'$, le sens de variation de $f$ et ses valeurs remarquables. |
| **Courbe représentative** | المنحنى الممثل | `courbes représentatives` | Ensemble des points $M(x;f(x))$ dans un repère. On la note $\mathcal{C}_f$. |
| **Repère orthonormé** | معلم متعامد ممنظم | · | Repère dont les deux axes sont perpendiculaires et ont la même unité. |
| **Axe des abscisses** | محور الأفاصيل | · | Axe horizontal du repère, d'équation $y=0$. |
| **Axe des ordonnées** | محور الأراتيب | · | Axe vertical du repère, d'équation $x=0$. |
| **Valeur absolue** | القيمة المطلقة | · | Distance d'un nombre à zéro : $\|x\|=x$ si $x\ge0$ et $\|x\|=-x$ si $x<0$. |
| **Équation** | معادلة | `équations` | Égalité qui contient une inconnue. Résoudre, c'est trouver toutes ses solutions. |
| **Inéquation** | متراجحة | `inéquations` | Inégalité qui contient une inconnue. Ses solutions forment souvent un intervalle. |
| **Système** | نظمة | `systèmes` | Plusieurs équations à résoudre en même temps, avec les mêmes inconnues. |
| **Changement de variable** | تغيير المتغير | `changement d’inconnue`, `changement d'inconnue` | On pose une nouvelle inconnue, comme $t=e^{x}$ ou $X=\ln x$, pour obtenir une équation plus simple. |

### B.2 Limites et continuité

| Terme | Arabe | Variantes admises | Définition pour l'élève |
|:------|:------|:------------------|:------------------------|
| **Continuité** | الاتصال | `continuité en un point`, `continuité sur un intervalle` | Une fonction est continue en un point quand sa limite en ce point est égale à sa valeur : sa courbe n'a ni trou ni saut. |
| **Partie entière** | الجزء الصحيح | · | La partie entière de $x$, notée $E(x)$, est le plus grand entier relatif qui ne dépasse pas $x$. |
| **Point de raccord** **[À valider]** | نقطة تغيّر صيغة الدالة | `points de raccord` | Pour une fonction définie par deux expressions, point où l'on passe de l'une à l'autre. On l'étudie à part. |
| **Théorème des valeurs intermédiaires** | مبرهنة القيم الوسيطية | `TVI` | Théorème qui assure qu'une fonction continue sur $[a;b]$ prend toutes les valeurs comprises entre $f(a)$ et $f(b)$. |
| **Dichotomie** | طريقة التفرع الثنائي | · | Méthode qui coupe l'intervalle en deux à chaque étape pour encadrer une solution de plus en plus finement. |
| **Racine n-ième** | الجذر من الرتبة n | `racines n-ièmes` | La racine $n$-ième de $a\ge0$ est le seul réel positif $y$ tel que $y^{n}=a$. |
| **Expression conjuguée** | المرافق | `quantité conjuguée`, `expressions conjuguées` | Expression par laquelle on multiplie pour faire disparaître une racine au numérateur ou au dénominateur. |

### B.3 Dérivation et étude de fonctions

| Terme | Arabe | Variantes admises | Définition pour l'élève |
|:------|:------|:------------------|:------------------------|
| **Nombre dérivé** | العدد المشتق | `nombres dérivés` | Limite finie du taux d'accroissement en $x_0$, notée $f'(x_0)$ : c'est la pente de la tangente. |
| **Taux d’accroissement** | معدل التغير | `taux d'accroissement` | Quotient $\dfrac{f(x)-f(x_0)}{x-x_0}$ : il mesure la variation moyenne de $f$ entre $x_0$ et $x$. |
| **Dérivable** | قابلة للاشتقاق | `dérivabilité` | Une fonction est dérivable en $x_0$ quand son taux d'accroissement en $x_0$ a une limite finie. |
| **Tangente** | مماس | `tangentes` | Droite qui touche la courbe en un point et a pour pente le nombre dérivé en ce point. |
| **Demi-tangente** | نصف مماس | `demi-tangentes` | Tangente d'un seul côté du point, obtenue avec une dérivée à droite ou à gauche. |
| **Approximation affine** | تقريب تآلفي | · | Remplacement de $f$ près de $x_0$ par sa tangente, pour calculer une valeur approchée. |
| **Extremum** | مطراف | `extremums` | Maximum ou minimum de $f$ : la plus grande ou la plus petite valeur, sur tout l'intervalle ou près d'un point. |
| **Dérivée seconde** | المشتقة الثانية | · | Dérivée de la dérivée, notée $f''$. Son signe donne la concavité de la courbe. |
| **Concavité** | التقعر | · | Sens dans lequel la courbe se courbe : vers le haut ou vers le bas. |
| **Point d’inflexion** | نقطة انعطاف | `point d'inflexion`, `points d’inflexion` | Point où la courbe traverse sa tangente et change de concavité. |
| **Branche infinie** | فرع لانهائي | `branches infinies` | Partie de la courbe qui part vers l'infini quand $x$ ou $f(x)$ tend vers l'infini. |
| **Branche parabolique** | فرع شلجمي | `branches paraboliques` | Branche infinie sans asymptote, qui part à l'infini dans la direction d'un axe. |
| **Asymptote oblique** | مقارب مائل | · | Droite $y=ax+b$, avec $a\neq0$, dont la courbe se rapproche à l'infini. |
| **Axe de symétrie** | محور تماثل | `axes de symétrie` | Droite qui partage la courbe en deux parties superposables par pliage. |
| **Centre de symétrie** | مركز تماثل | · | Point $\Omega$ tel que la courbe est inchangée par la symétrie de centre $\Omega$. |
| **Fonction périodique** | دالة دورية | `fonctions périodiques` | Fonction qui reprend les mêmes valeurs à chaque période $T$ : $f(x+T)=f(x)$. |
| **Primitive** | دالة أصلية | `primitives` | Une primitive de $f$ est une fonction $F$ dont la dérivée est $f$. |

### B.4 Suites numériques

| Terme | Arabe | Variantes admises | Définition pour l'élève |
|:------|:------|:------------------|:------------------------|
| **Suite numérique** | متتالية عددية | `suites numériques` | Liste de nombres $u_0$, $u_1$, $u_2$… numérotés par les entiers naturels. |
| **Suite arithmétique** | متتالية حسابية | `suites arithmétiques` | Suite où l'on passe d'un terme au suivant en ajoutant toujours le même nombre $r$. |
| **Suite géométrique** | متتالية هندسية | `suites géométriques` | Suite où l'on passe d'un terme au suivant en multipliant toujours par le même nombre $q$. |
| **Raison** | أساس | · | Nombre constant ajouté ($r$) ou multiplié ($q$) pour passer d'un terme au suivant. |
| **Terme général** | الحد العام | · | Expression de $u_n$ en fonction de $n$, qui donne directement n'importe quel terme. |
| **Sens de variation** | منحى التغيرات | · | Le fait qu'une suite ou une fonction soit croissante, décroissante ou constante. |
| **Majorée** | مكبورة | · | Une suite est majorée par $M$ quand tous ses termes sont inférieurs ou égaux à $M$. |
| **Minorée** | مصغورة | · | Une suite est minorée par $m$ quand tous ses termes sont supérieurs ou égaux à $m$. |
| **Bornée** | محدودة | · | Une suite bornée est à la fois majorée et minorée. |
| **Convergente** | متقاربة | `converge`, `convergence` | Une suite convergente a une limite finie $\ell$. |
| **Divergente** | متباعدة | `diverge` | Une suite divergente n'a pas de limite finie. |
| **À partir d’un certain rang** | ابتداء من رتبة معينة | `à partir d'un certain rang` | Pour tous les entiers $n$ plus grands qu'un entier fixé $n_0$. |
| **Récurrence** | الاستدلال بالترجع | `par récurrence` | Démonstration en deux temps : on vérifie au premier rang, puis on montre que la propriété passe d'un rang au suivant. |
| **Suite récurrente** | متتالية ترجعية | · | Suite définie par son premier terme et une relation $u_{n+1}=f(u_n)$. |
| **Théorème des gendarmes** **[À valider]** | مبرهنة التأطير | · | Si une suite est encadrée par deux suites qui ont la même limite, elle a aussi cette limite. |

### B.5 Logarithmes et exponentielles

| Terme | Arabe | Variantes admises | Définition pour l'élève |
|:------|:------|:------------------|:------------------------|
| **Logarithme népérien** | اللوغاريتم النبيري | `fonction logarithme népérien` | Fonction $\ln$ définie sur $]0;+\infty[$, qui transforme les produits en sommes. |
| **Nombre e** | العدد e | · | Le réel $e\approx2{,}718$ : c'est la solution de l'équation $\ln x=1$. |
| **Dérivée logarithmique** | المشتقة اللوغاريتمية | · | Quotient $\dfrac{u'}{u}$ : c'est la dérivée de $\ln\|u\|$. |
| **Logarithme décimal** | اللوغاريتم العشري | · | Logarithme de base $10$, noté $\log$ : $\log(10^{n})=n$. |
| **Base** | أساس | · | Le nombre $a>0$ dans $a^{x}$ ou dans $\log_a$ : on parle de base $a$. |
| **Fonction exponentielle** | الدالة الأسية النبيرية | `fonction exponentielle népérienne` | La fonction $x\mapsto e^{x}$, réciproque de $\ln$ : elle transforme les sommes en produits. |
| **Exponentielle de base a** | الدالة الأسية للأساس a | `exponentielle de base $a$` | La fonction $x\mapsto a^{x}=e^{x\ln a}$, avec $a>0$. |

### B.6 Calcul intégral

| Terme | Arabe | Variantes admises | Définition pour l'élève |
|:------|:------|:------------------|:------------------------|
| **Intégrale** | التكامل | `intégrales` | Nombre $\int_a^b f(x)\,\mathrm{d}x=F(b)-F(a)$, calculé avec une primitive $F$ de $f$. |
| **Bornes** | حدا التكامل | `bornes de l’intégrale` | Les nombres $a$ et $b$ écrits en bas et en haut du signe $\int$. |
| **Relation de Chasles** | علاقة شال | · | Elle découpe une intégrale en deux à un point intermédiaire $c$. |
| **Linéarité** | الخطية | · | Propriété qui permet d'intégrer une somme terme à terme et de sortir les constantes. |
| **Intégration par parties** | المكاملة بالأجزاء | `intégrer par parties` | Technique pour intégrer un produit $u\,v'$ en le remplaçant par une intégrale plus simple. |
| **Valeur moyenne** | القيمة المتوسطة | · | Nombre $\dfrac{1}{b-a}\int_a^b f(x)\,\mathrm{d}x$ : la hauteur moyenne de la courbe sur $[a;b]$. |
| **Domaine** | حيز | `domaines` | Partie du plan limitée par des courbes et des droites, dont on calcule l'aire. |
| **Aire** | مساحة | · | Mesure de la surface d'un domaine, exprimée en unités d'aire. |
| **Unité d’aire** | وحدة قياس المساحة | `unité d'aire`, `u.a` | Aire du rectangle construit sur les deux vecteurs unités du repère. On note u.a. |
| **Solide de révolution** | مجسم دوراني | · | Solide obtenu quand une courbe fait un tour complet autour de l'axe des abscisses. |
| **Variable d’intégration** | متغير التكامل | `variable d'intégration` | Lettre écrite avant $\mathrm{d}x$ dans une intégrale. On peut la changer sans changer la valeur. |

### B.7 Dénombrement et probabilités

| Terme | Arabe | Variantes admises | Définition pour l'élève |
|:------|:------|:------------------|:------------------------|
| **Dénombrement** | التعداد | `dénombrer` | Technique pour compter les résultats possibles sans les écrire un par un. |
| **Cardinal** | رئيسي | · | Nombre d'éléments d'un ensemble fini $E$, noté $\text{Card}(E)$. |
| **Arrangement** | ترتيبة | `arrangements` | Choix ordonné de $p$ objets parmi $n$ : l'ordre compte. |
| **Permutation** | تبديلة | `permutations` | Façon de ranger $n$ objets dans un ordre : il y en a $n!$. |
| **Combinaison** | تأليفة | `combinaisons` | Choix de $p$ objets parmi $n$ sans tenir compte de l'ordre. |
| **Tirage simultané** | سحب تآني | `tirages simultanés`, `tire simultanément`, `tirage est simultané` | On tire les objets en même temps, d'un seul coup : l'ordre ne compte pas. |
| **Tirage successif** | سحب بالتتابع | `tirages successifs`, `tire successivement` | On tire les objets l'un après l'autre : l'ordre compte. |
| **Avec remise** | بإحلال | · | On remet l'objet tiré avant le tirage suivant : le même objet peut sortir plusieurs fois. |
| **Sans remise** | بدون إحلال | · | On ne remet pas l'objet tiré : il ne peut plus sortir. |
| **Expérience aléatoire** | تجربة عشوائية | `expériences aléatoires` | Expérience dont on connaît les résultats possibles, mais pas celui qui va se produire. |
| **Univers** | كون الإمكانيات | · | Ensemble de toutes les issues possibles d'une expérience aléatoire, noté $\Omega$. |
| **Issue** | إمكانية | `issues` | Un résultat possible d'une expérience aléatoire. |
| **Événement** | حدث | `événements` | Partie de l'univers : un ensemble d'issues qui vérifient une même condition. |
| **Événement contraire** | الحدث المضاد | `événements contraires` | Événement réalisé exactement quand $A$ ne l'est pas. On le note $\overline{A}$. |
| **Incompatibles** | غير منسجمين | `incompatible` | Deux événements incompatibles ne peuvent pas se réaliser en même temps : $A\cap B=\varnothing$. |
| **Probabilité conditionnelle** | الاحتمال الشرطي | `probabilités conditionnelles` | Probabilité d'un événement quand on sait qu'un autre événement est réalisé. |
| **Arbre pondéré** | شجرة الاحتمالات | `arbres pondérés` | Schéma en branches où chaque branche porte une probabilité. |
| **Probabilités totales** | صيغة الاحتمالات الكلية | · | Formule qui calcule $P(B)$ en additionnant les cas qui mènent à $B$. |
| **Événements indépendants** | حدثان مستقلان | `deux événements indépendants` | La réalisation de l'un ne change pas la probabilité de l'autre. |
| **Épreuve** | اختبار | `épreuves` | Expérience aléatoire que l'on peut répéter dans les mêmes conditions. |
| **Variable aléatoire** | متغير عشوائي | `variables aléatoires` | Fonction qui associe un nombre réel à chaque issue d'une expérience aléatoire. |
| **Loi de probabilité** | قانون الاحتمال | · | Tableau qui donne chaque valeur de $X$ et sa probabilité. |
| **Espérance** | الأمل الرياضي | `espérance mathématique` | Valeur moyenne de $X$ si l'on répète l'expérience un très grand nombre de fois. |
| **Variance** | المغايرة | · | Nombre qui mesure la dispersion des valeurs de $X$ autour de l'espérance. |
| **Écart-type** | الانحراف الطرازي | · | Racine carrée de la variance, notée $\sigma(X)$. |
| **Loi binomiale** | القانون الحداني | · | Loi du nombre de succès dans $n$ épreuves répétées et indépendantes. |
| **Succès** | نجاح | · | Dans une épreuve répétée, résultat que l'on compte. |
| **Au moins** | على الأقل | `au moins un`, `au moins une` | « Au moins un » veut dire un ou plusieurs. Son contraire est « aucun ». |
| **Au plus** | على الأكثر | · | « Au plus deux » veut dire zéro, un ou deux. |
| **Exactement** | بالضبط | · | « Exactement $k$ » veut dire $k$, ni plus ni moins. |

### B.8 Consignes (catégorie `consigne`)

| Terme | Arabe | Variantes admises | Définition pour l'élève |
|:------|:------|:------------------|:------------------------|
| **Montrer que** | بيّن أن ؛ برهن أن | `montrons que`, `démontrer que`, `démontrons que`, `prouver que`, `prouvons que` | Consigne qui demande une justification complète, pas seulement un résultat. |
| **Vérifier que** | تحقق من أن | `vérifions que`, `on vérifie que` | Consigne qui demande de contrôler qu'un résultat donné est vrai, souvent par un calcul direct. |
| **En déduire** | استنتج | `en déduire que`, `on en déduit`, `déduisons` | Consigne qui demande d'utiliser le résultat de la question précédente. |
| **On admet que** | نقبل أن | `admettons que` | On utilise ce résultat sans le démontrer : il devient une donnée de l'exercice. |
| **Déterminer** | حدّد | `déterminons` | Consigne qui demande de trouver une valeur, un ensemble ou une expression, en justifiant. |
| **Calculer** | احسب | `calculons` | Consigne qui demande une valeur, avec les étapes du calcul. |
| **Justifier** | علّل | `justifions` | Consigne qui demande la raison d'un résultat : une propriété, un théorème ou un calcul. |
| **Étudier** | ادرس | `étudions` | Consigne qui demande une étude complète : signe, variations ou limites, selon la question. |
| **Résoudre** | حلّ | `résolvons` | Consigne qui demande de trouver toutes les solutions, en vérifiant le domaine. |
| **Encadrer** | أطّر | `encadrons` | Consigne qui demande deux nombres : l'un plus petit, l'autre plus grand que la valeur cherchée. |
| **Interpréter graphiquement** | أوّل مبيانيا | `interpréter géométriquement` | Consigne qui demande de dire ce que le résultat signifie sur la courbe. |
| **Dresser le tableau de variations** | ضع جدول تغيرات الدالة | `dresser un tableau de variations` | Consigne qui demande le tableau complet : signe de la dérivée, flèches, limites et valeurs aux bornes. |

### B.9 Connecteurs (catégorie `connecteur`)

| Terme | Arabe | Variantes admises | Définition pour l'élève |
|:------|:------|:------------------|:------------------------|
| **Donc** | إذن | `par conséquent` | Connecteur qui annonce la conséquence logique de ce qui précède. |
| **Si et seulement si** | إذا وفقط إذا | · | Les deux phrases sont équivalentes : chacune entraîne l'autre. |
| **Il existe** | يوجد | · | Annonce qu'au moins un objet vérifie la condition. |
| **Pour tout** | لكل | `pour tous` | Annonce que la propriété est vraie pour chaque valeur, sans exception. |
