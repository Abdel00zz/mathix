# Scénario : calcul de probabilités

Leçon filmée `public/lecons/probabilites/`, 2e bac Sciences expérimentales. Douze paragraphes, quinze pauses guidées et vingt-quatre questions de fin de chapitre.
Programme couvert : « Calcul de probabilités », en entier, du principe fondamental du dénombrement à la loi binomiale.

## L'élève visé

Un élève moyen, qui a 10 sur 20.

| Il sait | Il croit | Il craint |
|---|---|---|
| lancer un dé, tirer une boule, calculer une fréquence | « deux cas possibles, donc une chance sur deux » | de choisir entre $n^p$, $A_n^p$ et $C_n^p$ |
| multiplier et simplifier des fractions | qu'après trois piles, face est plus probable | les lettres $P_A(B)$ |
| lire un tableau | que $E(X)$ est le résultat le plus probable | les exercices sans figure |

## Le fil

Une urne contient **3 boules rouges et 2 bleues**. On en tire deux. *Même couleur, ou deux couleurs : sur quoi parier ?*
Le choix initial est libre et conservé localement. Au chapitre 8, l’élève le confronte à la probabilité calculée.

- **Paragraphe 1** : on joue beaucoup de parties. La fréquence de « deux couleurs » se stabilise près de $0{,}6$. Le nombre est là, sans explication.
- **Paragraphes 2 à 4** : pour l'expliquer, il faut compter. Arbre, tableau, puis tableau plié : $25$, $20$, $10$.
- **Paragraphes 5 et 6** : le dé donne le langage (univers, événement, réunion, contraire).
- **Paragraphe 8** : l'arbre pondéré donne $\frac35\times\frac24+\frac25\times\frac34=\frac{6}{10}$. C'est le nombre de la courbe. L'énigme est résolue.
- **Paragraphes 10 et 11** : la même urne donne une variable aléatoire, son espérance $1{,}2$ et son écart type $0{,}6$.

L'urne ne change jamais de contenu : l'élève n'a qu'une situation à comprendre. Les exemples (dé, pièce, podium, graines) viennent autour.

## Les douze paragraphes

| | Paragraphe | L'idée | L'erreur visée | Ce que montre l'image |
|---|---|---|---|---|
| 1 | Fréquence et probabilité | la fréquence s'agite, puis se stabilise | « une chance sur deux » | l'urne joue, la courbe avance avec elle ; une deuxième série rejoint la même hauteur |
| 2 | Principe fondamental | des choix l'un après l'autre se multiplient | $5+4=9$ | un arbre de choix : $5$ branches, puis $4$ à chaque bout |
| 3 | Arrangements | l'ordre compte ; la boule revient, ou non | oublier que la même boule ne sort pas deux fois | un tableau de $25$ cases ; sa diagonale s'éteint : $20$ |
| 4 | Combinaisons | sans ordre, chaque groupe est compté $p!$ fois | compter $\{2\,;4\}$ et $\{4\,;2\}$ | le tableau se replie sur lui-même : $10$ |
| 5 | Probabilité d'un événement | cas favorables sur cas possibles, **si** tous ont la même chance | « onze sommes, donc $\frac1{11}$ » | $36$ couples tombent dans la colonne de leur somme |
| 6 | Réunion et contraire | ce qui est commun se compte une seule fois | $\frac6{36}+\frac6{36}$ | une ligne et une colonne se croisent ; puis les $25$ autres cases |
| 7 | Probabilité conditionnelle | une information change l'univers | diviser par $P(B)$, ou par le total | des lignes du tableau s'éteignent : on compte dans ce qui reste |
| 8 | Arbre de probabilités | multiplier le long d'un chemin, ajouter entre les chemins | garder $\frac35$ au deuxième tirage | à chaque bout de branche, ce qui reste dans l'urne |
| 9 | Indépendance | savoir $A$ ne change rien pour $B$ | « face va bien finir par sortir » | un carré partagé : hauteurs différentes, puis égales ; une pièce sans mémoire |
| 10 | Variable aléatoire | un nombre pour chaque résultat, puis sa loi | oublier un des deux chemins de $X=1$ | les résultats glissent vers $0$, $1$ et $2$ ; des barres |
| 11 | Espérance et écart type | un point d'équilibre, puis une dispersion | « $1{,}2$ rouge, c'est impossible » | des poids sur une règle ; le pivot cherche sa place |
| 12 | Loi binomiale | compter les chemins qui ont $k$ succès | oublier $C_n^k$ | trois graines, huit chemins, trois d'entre eux s'allument |

## Relu avec les yeux de cet élève

1. Le programme demande d'**éviter toute présentation théorique**. La première définition vient après l'expérience, jamais avant.
2. Trois formules de dénombrement d'un coup le perdent. Ici, c'est un seul tableau que l'on transforme : plein, sans diagonale, plié.
3. « Cas favorables sur cas possibles » s'applique de travers dès que les cas n'ont pas la même chance. Le paragraphe 5 le montre aussitôt.
4. Il remplit un arbre sans savoir d'où viennent les fractions. À chaque branche, l'urne qui reste est dessinée.
5. Il confond « indépendants » et « incompatibles ». Le carré montre l'indépendance par deux hauteurs égales ; une question porte sur la confusion.
6. La loi binomiale arrive d'habitude comme une formule. Ici, on compte d'abord trois chemins sur l'arbre ; $C_3^2$ leur donne un nom.

## Les nombres, tous recalculés

| Situation | Valeur |
|---|---|
| Tirages de 2 boules parmi 5 : avec remise ; sans remise ; ensemble | $5^2=25$ ; $A_5^2=20$ ; $C_5^2=10$ |
| Podium de 8 coureurs | $A_8^3=336$ |
| Deux dés, somme 7 ; au moins un 6 | $\frac6{36}$ ; $\frac{11}{36}$ |
| Deuxième rouge, sachant que la première est rouge | $\frac6{12}=\frac12$ |
| Deux couleurs, sans remise | $\frac{12}{20}=\frac{6}{10}$ |
| Nombre de rouges : loi, espérance, variance, écart type | $0{,}1$ ; $0{,}6$ ; $0{,}3$ ; $1{,}2$ ; $1{,}8-1{,}44=0{,}36$ ; $0{,}6$ |
| Cinq graines, $p=0{,}8$ : quatre germent | $5\times0{,}8^4\times0{,}2=0{,}4096$ |

## Règles de l'image

- Une boule rouge est corail, une bleue est bleue, dans tous les paragraphes. L'or désigne ce que l'on compte. Le violet, un deuxième événement.
- Une phrase, une image : l'objet nommé est à l'écran quand on le nomme. Aucun nombre n'apparaît sur l'image avant la phrase qui l'explique.
- Le hasard est simulé une fois pour toutes, avec une graine fixe : l'élève et le professeur voient la même série.
- Notations de la classe : $P(A)$, $\overline A$, $P_A(B)$, $A_n^p$, $C_n^p$, $\operatorname{Card}$.

## Expérience libre et retour sur le pari

Le bouton « Expérience libre » ouvre une simulation indépendante du film. La série filmée est reproductible. Ici les élèves obtiennent des séries différentes. Inviter deux élèves à comparer leurs résultats après 10 puis 1 000 parties.

| Règle | Échantillon équiprobable | Probabilité de deux couleurs |
|---|---|---|
| Sans remise | 20 couples ordonnés | $12/20=0{,}60$ |
| Avec remise | 25 couples ordonnés | $12/25=0{,}48$ |
| Ensemble | 10 poignées | $6/10=0{,}60$ |

Avant d’afficher le calcul, demander ce que change la remise et ce que change l’ordre. Le premier changement autorise une boule à ressortir. Le second divise dans la même proportion les nombres de cas favorables et possibles du tirage sans remise.

Le bilan compte les 24 questions finales. Les 15 pauses guidées restent formatives. Lors de la révision, les pauses se rejouent même si un score existe déjà.
