# Scénario : arithmétique dans ℤ, leçon A

Leçon filmée `public/lecons/arithmetique-pgcd/`, 2e bac Sciences mathématiques. Un récit, neuf chapitres, neuf pauses, et aucune question de fin depuis le 2 janvier 2027.
Contenu : PGCD et PPCM, algorithme d'Euclide, théorèmes de Bézout et de Gauss, équation $ax+by=c$, PGCD de plusieurs entiers.
Deux leçons restent à écrire pour finir le chapitre : B (congruences, nombres premiers) et C ($\mathbb Z/n\mathbb Z$, cryptographie, numération).

## L'élève visé

Un élève moyen de Sciences mathématiques.

| Il sait | Il croit | Il craint |
|---|---|---|
| diviser, trouver les diviseurs d'un petit nombre | que « premiers entre eux » veut dire « premiers » | la remontée de l'algorithme d'Euclide |
| la division euclidienne de tronc commun | que $a$ divise $bc$ suffit pour que $a$ divise $b$ ou $c$ | les lettres $u$, $v$, $\alpha$, $\beta$ |
| tracer une droite | que $au+bv=6$ donne $a\wedge b=6$ | d'oublier des solutions |

## Le fil

Deux nombres traversent la leçon : **54 et 21**.

- **Chapitre 2** : le plus grand carré qui pave un rectangle de 54 sur 21 a pour côté $3$.
- **Chapitre 3** : en blocs de $3$, il reste $18$ et $7$, premiers entre eux.
- **Chapitre 7** : $3$ divise $906$, donc $54x+21y=906$ a des solutions.
- **Chapitre 8** : on les trouve toutes. Trois couples seulement sont positifs.

## Les chapitres

| | Chapitre | L'idée | L'erreur visée | Ce que montre l'image |
|---|---|---|---|---|
| 0 | La lettre de Fermat | une propriété de 1640 sert à coder des messages | | le portrait, 126 points en 7 rangs, 240 points en 5 rangs, un cadenas |
| 1 | PGCD et PPCM | ce que deux nombres ont en commun | un PGCD négatif | les diviseurs communs se rejoignent ; les bonds de 6 et de 9 se retrouvent en 18 |
| 2 | Algorithme d'Euclide | un carré qui pave tout pave aussi la bande qui reste | donner le dernier quotient, ou $0$ | le rectangle se remplit de carrés, une division par ligne |
| 3 | Nombres premiers entre eux | on retire tout ce qui est commun | « premiers entre eux » et « premiers » | deux barres découpées en blocs de 3 |
| 4 | Théorème de Bézout | atteindre le PGCD avec des bonds de $a$ et de $b$ | $au+bv=8$ donnerait $a\wedge b=8$ | un bond de 9, deux bonds de 4 en arrière |
| 5 | Coefficients de Bézout | on remonte les divisions, reste par reste | calculer les produits trop tôt | la division utilisée s'encadre, les deux « ? » se remplissent |
| 6 | Théorème de Gauss | une hypothèse en plus permet de conclure | oublier $a\wedge b=1$ | 72 points en rangs de 12 ; puis la preuve, trois tuiles et trois flèches |
| 7 | L'équation $ax+by=c$ | $ax+by$ est toujours un multiple de $a\wedge b$ | chercher des solutions qui n'existent pas | une droite passe entre les points ; ses voisines en touchent |
| 8 | Toutes les solutions | d'une solution, on passe à toutes les autres | changer $x$ sans changer $y$ | un escalier de $+7$ et $-18$ sur la droite |
| 9 | Plusieurs entiers | on avance deux par deux | « dans leur ensemble » et « deux à deux » | un triangle 6, 10, 15 : $1$ au centre, $2$, $3$ et $5$ sur les côtés |

## Ce qui a changé après examen du premier scénario

1. La pause du chapitre 1 ne se sert plus de $\vee$ avant sa définition.
2. L'égalité $54\wedge21=21\wedge12$ est expliquée par l'image, au lieu d'être admise.
3. Gauss a une **preuve courte**, par Bézout : $acu+bcv=c$.
4. La propriété « $a/n$, $b/n$ et $a\wedge b=1$, donc $ab/n$ » est ajoutée, avec son contre-exemple $8$, $12$, $48$.
5. Le calcul de $u$ et $v$ tient en cinq lignes. Les deux sommes utiles sont écrites à part : $1+53=54$ et $-9\times54-1=-487$.
6. La solution $(604\,;-1510)$ est loin du dessin. On revient aux trois couples positifs, que l'on voit.
7. « Premiers entre eux dans leur ensemble » a sa définition, et Bézout pour trois entiers est énoncé avec sa condition.
8. Les titres sont des noms de notion, jamais des questions.
9. Coquille du manuel, page 120 : dans $280=147\times1+133$, il imprime $113$. La leçon écrit $133$.

## Notations

La leçon suit le manuel : $a/b$ pour « $a$ divise $b$ », $a\wedge b$ et $a\vee b$. La fiche express du même chapitre écrit $a\mid b$, sans $\wedge$ ni $\vee$.

## Les nombres, tous recalculés

| Situation | Valeur |
|---|---|
| Récit | $2^7-2=126=7\times18$ ; $3^5-3=240=5\times48$ |
| $6$ et $9$ ; $-7$ et $16$ ; $-12$ et $-30$ | PGCD $3$, PPCM $18$ ; PGCD $1$, PPCM $112$ ; PGCD $6$ |
| $54\wedge21$ | restes $12$, $9$, $3$, $0$ : PGCD $3$ |
| $6468\wedge1547$ | restes $280$, $147$, $133$, $14$, $7$, $0$ : PGCD $7$ |
| $9\times1+4\times(-2)$ ; $9\times5+4\times(-11)$ | $1$ ; $1$ |
| $1452\times54+161\times(-487)$ | $78408-78407=1$ |
| $54\times2+21\times(-5)$ | $3$ ; multiplié par $302$ : $54\times604+21\times(-1510)=906$ |
| Solutions de $54x+21y=906$ | $(604+7k\,;-1510-18k)$ ; positives pour $k=-86$, $-85$, $-84$ : $(2\,;38)$, $(9\,;20)$, $(16\,;2)$ |
| Solutions de $41x-10y=2018$ | $(2018+10k\,;8072+41k)$ |
| $12$, $15$ et $30$ | PGCD $3$, PPCM $60$ |
| $6$, $10$ et $15$ | PGCD $1$, PPCM $30$, produit $900$ ; $6+10-15=1$ |
