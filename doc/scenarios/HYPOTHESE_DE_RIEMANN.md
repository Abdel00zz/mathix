# Scénario : l'hypothèse de Riemann

Leçon filmée `public/lecons/riemann/`, culture mathématique, à partir de la 2e année du bac. Huit paragraphes, seize questions.
Titre : « Le rythme des nombres premiers ». Elle continue la série « Compter l'infini », « Tout est onde », « Une fonction est un point ».

## L'élève visé

Un élève moyen de terminale, curieux. Il connaît le logarithme, les suites, les nombres complexes et un peu les intégrales.

| Il sait | Il croit | Il craint |
|---|---|---|
| reconnaître un nombre premier, décomposer un entier | que les nombres premiers sont placés au hasard | la lettre $\zeta$ et les formules sans fin |
| lire une courbe | qu'un problème célèbre est forcément incompréhensible | de ne pas voir à quoi cela sert |
| placer un complexe dans le plan | qu'un ordinateur qui vérifie dix mille milliards de cas a tout démontré | |

## Le fil

**Un escalier.** Il monte d'une marche à chaque nombre premier. De près, les marches n'ont aucun rythme. De loin, l'escalier est une courbe
parfaite. D'où vient cet ordre, et que cache ce qui reste ?

La réponse arrive au paragraphe 7 : l'escalier est une courbe lisse **plus des ondes**. Chaque onde vient d'un zéro de la fonction zêta.
L'hypothèse de Riemann dit que ces zéros sont tous sur une même droite : aucune onde ne crie plus fort que les autres.

L'escalier est toujours le même, de la première à la dernière image. Il garde sa couleur, l'or.

## Les huit paragraphes

| | Paragraphe | L'idée | L'erreur visée | Ce que montre l'image |
|---|---|---|---|---|
| 1 | Trier les entiers | on retire les multiples ; ce qui reste fabrique tous les autres | croire que $1$ est premier, ou $91$ | cent cases ; les multiples de 2, 3, 5, 7 s'éteignent vague après vague ; il en reste 25 |
| 2 | Escalier des nombres premiers | une marche à chaque nombre premier | « de loin aussi, c'est du hasard » | l'escalier jusqu'à 30, puis la vue recule jusqu'à 1 000 : il devient lisse |
| 3 | La courbe de Gauss | près de $x$, environ un entier sur $\ln x$ est premier | prendre une estimation pour une égalité | l'aire sous $\dfrac{1}{\ln t}$ grandit ; la même valeur monte à côté de l'escalier |
| 4 | Le produit d'Euler | chaque entier s'écrit d'une seule façon : une somme devient un produit | additionner les facteurs au lieu de les multiplier | un tableau $2^a\times3^b$ où chaque entier a une seule case ; deux barres arrivent à la même hauteur |
| 5 | Le paysage de zêta | la fonction se prolonge aux nombres complexes ; elle a un sommet et des puits | « un zéro, c'est là où $s=0$ » | un relief en 3D : un pic en $1$, des puits alignés |
| 6 | Marcher sur la droite | sur la droite critique, la valeur passe exactement par $0$ | « elle passe près de zéro » | à gauche le point monte sur la droite ; à droite sa valeur tourne et traverse l'origine |
| 7 | La musique des nombres premiers | courbe lisse plus ondes égale escalier | « les ondes sont une image » | on ajoute 1, 10, puis 200 ondes : la courbe épouse les marches |
| 8 | Hypothèse de Riemann | tous les zéros sur une droite ; l'escalier s'écarte le moins possible de sa courbe | « dix mille milliards d'essais suffisent » | les zéros alignés ; un seul s'écarte, son onde grossit ; il revient |

## Relu avec les yeux de cet élève

1. Commencer par la formule de zêta l'aurait perdu. Elle n'arrive qu'au paragraphe 4, et pour un seul nombre : $2$.
2. « Prolonger une fonction » ne s'explique pas en trente secondes. On le dit tel quel : il existe une seule façon naturelle de la prolonger.
   On ne laisse pas croire que la somme infinie marche encore à gauche.
3. Le relief montre $\ln|\zeta|$, pas $\zeta$. La phrase dit « plus le sol descend, plus la valeur est proche de zéro ».
4. Au paragraphe 7, la même image que le paragraphe 2 revient. Il reconnaît son escalier avant de lire quoi que ce soit.
5. Dire seulement « les zéros sont sur une droite » laisse froid. Le paragraphe 8 montre ce qui se passerait sinon.

## Ce que l'on dit de la preuve

État au 1er janvier 2027. Le 20 novembre 2026, une preuve écrite pour ordinateur a été publiée ; la communauté Lean l'a vérifiée le lendemain
([annonce](https://leanprover-community.github.io/blog/posts/riemann-hypothesis/)). Des mathématiciens la relisent encore, et aucune revue ne l'a publiée.
La leçon le dit en une phrase datée, sans nom ni triomphe. **À revoir si la situation change** : paragraphe 8, et une question.

## Les nombres, tous recalculés

| Ce qu'on affirme | Valeur |
|---|---|
| Nombres premiers jusqu'à 100 ; 1 000 ; 1 000 000 | 25 ; 168 ; 78 498 |
| Courbe de Gauss $\int_2^{x}\frac{dt}{\ln t}$ en 1 000 ; 1 000 000 | 176,6 ; 78 626,5 |
| $1+\frac14+\frac19+\cdots$ | $\frac{\pi^2}{6}\approx1{,}645$ |
| Trois premiers zéros, hauteur | 14,13 ; 21,02 ; 25,01 |
| Escalier en 100,5 avec 0, 10 et 200 ondes | 25,76 ; 25,46 ; 25,00 (vrai : 25) |

Les 200 zéros et les courbes sont calculés par [hypothese_de_riemann.py](hypothese_de_riemann.py), sans bibliothèque. Le relief et la marche sont calculés
par les scènes elles-mêmes, avec la même formule.

## Règles de l'image

- Or : les nombres premiers et leur escalier. Bleu : la courbe lisse. Corail : les zéros et leurs ondes. Violet : la droite critique.
- Une phrase, une image : l'objet nommé est à l'écran quand on le nomme. Rien n'est écrit sur l'image que la phrase n'utilise.
- Un seul relief en 3D, au paragraphe 5. Partout ailleurs, l'image est à plat.
