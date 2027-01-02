# Les nombres complexes · Ouverture et douze paragraphes

Leçon filmée pour la 2e année du bac, Sciences expérimentales. Source : [public/lecons/nombres-complexes](../../public/lecons/nombres-complexes/video.json).
Programme officiel, partie 4. Notations de la fiche du chapitre : $(O\,;\vec e_1,\vec e_2)$, $[2\pi]$, $z=re^{i\theta}$.

## Ouverture · D’un nombre inutile aux antennes

Un récit de 38 secondes, en neuf phrases. **L’élève n’a rien à faire** : ni question, ni pause, ni calcul. Il regarde, et il sait pourquoi il apprend la suite.

**L’idée.** Un seul savant, un seul livre, et un retournement. En 1545, Jérôme Cardan écrit deux nombres que personne ne comprend et les juge « aussi subtils qu’inutiles ». Ces nombres sont aujourd’hui dans le téléphone de l’élève.

| Moment | À l’écran | Ce qui bouge |
|---|---|---|
| 1545 | la page de titre de son livre, avec son portrait | le regard part du visage et recule jusqu’au livre entier |
| Son problème | $x+y=10$ et $xy=40$ | le livre glisse à droite et s’incline, le problème s’écrit à gauche |
| Son audace | $5+\sqrt{-15}$ et $5-\sqrt{-15}$ | le problème monte et rapetisse, les deux nombres prennent sa place |
| Le doute | le compte est bon, puis tout s’assombrit | l’or s’allume sur $10$ et $40$, puis la lumière baisse |
| Le retournement | un plan, deux points, deux flèches | **les deux nombres deviennent les deux points** |
| Le téléphone | seize points, et une antenne | le plan glisse à gauche ; la flèche saute d’un point à l’autre, comme le signal |
| L’IRM | une spirale, et un cerveau | la même flèche tourne en raccourcissant |
| Le courant | un cercle, une onde, la centrale Noor | la hauteur de la flèche dessine l’onde dans le ciel de Ouarzazate |
| Le besoin | un « ? » au carré, égal à $-1$ | tout se retire ; le triangle du paragraphe 1 est annoncé |

**Un seul objet traverse le récit** : une flèche dans un plan. Elle porte le message, l’image médicale et le courant. C’est celle de toute la leçon.

**Ce que l’image simplifie.** Seize points : c’est la grille 16-QAM, l’une de celles des téléphones et du Wi-Fi. La spirale est l’allure du signal reçu par un appareil d’IRM ; l’image se calcule ensuite à partir d’un très grand nombre de ces mesures. La phrase sur Noor parle du courant envoyé sur le réseau, qui est alternatif.

**Les sources des faits.** Cardan, *Ars Magna*, chapitre 37 : [MacTutor](https://mathshistory.st-andrews.ac.uk/Biographies/Cardan/). Antennes : [IEEE](https://technav.ieee.org/topic/constellation-diagram/). IRM : [Rochester Institute of Technology](https://www.cis.rit.edu/htbooks/mri/chap-10/detail/det-h-1.html). Courant alternatif : [Steinmetz, 1893](https://en.wikipedia.org/wiki/Charles_Proteus_Steinmetz).

**Les images**, recadrées et teintées aux couleurs de la leçon. L’écran de fin les cite (`credits`).

| Fichier | Sujet | Licence |
|---|---|---|
| `livre.webp` | [page de titre de l’*Ars Magna*](https://commons.wikimedia.org/wiki/File:ArsMagna.jpg), 1545 | domaine public |
| `antenne.webp` | [antenne de téléphone](https://commons.wikimedia.org/wiki/File:Cell_tower_aerial.jpg), Wikideas1 | CC0 |
| `irm.webp` | [cerveau vu par IRM](https://commons.wikimedia.org/wiki/File:MRI_of_Human_Brain.jpg), Asnaebsa | CC BY-SA 4.0 |
| `noor.webp` | [centrale Noor, Ouarzazate](https://commons.wikimedia.org/wiki/File:Noor_1_and_2_-_Ouarzazate_Solar_Power_Station_(48962353822).jpg), Richard Allaway | CC BY 2.0 |

**Écarté.** L’activité du rectangle et de la jauge, avec ses trois pauses : une introduction raconte, elle n’interroge pas. L’équation $x^3=15x+4$ : elle vient de Bombelli et demande une formule hors programme. Une galerie de savants.

**Le passage au paragraphe 1.** La dernière phrase annonce un triangle. Le paragraphe 1 s’ouvre sur lui et cherche des nombres qui font tourner : le nombre de carré $-1$ est le quart de tour. Il n’est pas nommé ici.

Ce passage n’a pas encore de voix enregistrée : il se lit en silence (`null` dans `narration.reperes`).

Les 13 chapitres comprennent 20 pauses guidées avant la correction, et aucune question de fin : elles ont été retirées le 2 janvier 2027, car l'application a sa page de quiz. Les pauses font avancer l'élève ; il n'y a pas de score. Une pause guidée attend une réponse puis une action explicite sur « Voir la suite ». Les numéros ci-dessous restent ceux des douze fichiers d’origine, après le fichier `0-histoire.py`.

## 1. L'élève à qui l'on parle

Un élève moyen, seul devant l'écran, qui a la fiche à côté de lui.

| Il sait | Il croit | Il craint |
|---|---|---|
| développer, calculer $\Delta$ | que $i$ « n'existe pas », que c'est un jeu d'écriture | les longues listes de formules |
| placer un point, additionner deux vecteurs | qu'un calcul et une figure sont deux chapitres séparés | la trigonométrie |
| lire $\cos$ et $\sin$ sur le cercle | qu'une propriété s'apprend par cœur | de ne pas savoir par où commencer |

Trois règles en découlent :

- **Une seule idée neuve à la fois**, et jamais un symbole avant l'image qui le justifie.
- **Un seul fil** : un nombre est un point. *Ajouter déplace, multiplier fait tourner.* Chaque paragraphe ajoute un mot à cette phrase.
- **Une énigme géométrique**, posée après l’ouverture, résolue à la fin avec les outils appris.

## 2. L'énigme

On donne $A(1)$ et $B(3+2i)$, sur le quadrillage. Le triangle $ABC$ est équilatéral. Où est exactement $C$ ?

- L'œil répond « $3i$ ». Il se trompe de peu : la figure ne suffit pas.
- La réponse, $2-\sqrt3+i(1+\sqrt3)$, n'est pas sur le quadrillage. Il faut un calcul qui fait tourner.
- C'est une question d'examen national : l'image d'un point par une rotation, puis la nature d'un triangle.

Écarté : le quatrième coin d'un carré. L'élève le trouve en comptant les carreaux, et n'a pas besoin de nouveaux nombres.

## 3. Les 12 paragraphes

La dernière colonne est un contrat : elle dit ce que l'image montre **pendant** la phrase. Une phrase sans image juste ne passe pas.

| § | Idée neuve | Ce que l'élève croit | L'image, et la phrase qu'elle porte |
|---|---|---|---|
| 1. L'ensemble $\mathbb C$ | $i^2=-1$ | « un carré est toujours positif » | Le triangle et son « ? ». Puis la flèche de $1$ : un demi-tour donne $-1$ ; deux quarts de tour le donnent aussi. Le premier s'arrête hors de la droite : c'est $i$. |
| 2. Forme algébrique et affixe | un nombre = un point | « la partie imaginaire est $2i$ » | Trois pas à droite, deux vers le haut. Les deux longueurs portent leur nom. Deux points différents glissent l'un sur l'autre : les nombres sont égaux. |
| 3. Somme et vecteurs | ajouter déplace | « $\overrightarrow{AB}$, c'est $z_A-z_B$ » | Deux flèches bout à bout. Une flèche étirée, puis retournée. Un parallélogramme à terminer. |
| 4. Produit et puissances de $i$ | multiplier par $i$ tourne | « $(1+2i)^2=1+4i^2$ » | Un rectangle en quatre morceaux : celui de $i^2$ change de signe. Puis $3+i$ devient $-1+3i$ : un quart de tour. |
| 5. Conjugué et quotient | $z\bar z$ est réel | « conjugué = opposé » | Le reflet dans l'axe réel. Le même rectangle : les deux morceaux en $i$ se compensent. Le dénominateur arrive sur l'axe réel. |
| 6. Module et distance | $\lvert z_B-z_A\rvert=AB$ | « $\lvert 3-4i\rvert=-1$ » | Un triangle rectangle de côtés 4 et 3. Le vecteur $\overrightarrow{AB}$ glisse jusqu'à $O$. Un point à distance fixe trace un cercle. |
| 7. Argument, forme trigonométrique | une direction se mesure | « le cosinus suffit » | Des points de même module, dans des directions différentes. L'angle s'ouvre, $x$ et $y$ suivent. |
| 8. Produit, notation exponentielle | les angles s'ajoutent | « que vient faire $e$ ici ? » | Le triangle de $z$ tourne de l'angle de $z'$. Un point fait le tour du cercle. |
| 9. Moivre et Euler | une somme de conjugués est réelle | « linéariser ne sert à rien » | Un point avance d'un même angle. Un losange dont le bout reste sur l'axe réel. La courbe de $\cos^2x$, qui ondule autour de $\dfrac12$. |
| 10. Équation du second degré | $\Delta<0$ a deux solutions | « pas de solution » | La parabole monte. En dessous, les deux solutions se rejoignent, puis quittent la droite, symétriques. |
| 11. Angle, alignement, cocyclicité | un quotient compare deux flèches | « je ne sais pas quel point mettre en haut » | Deux flèches partent de $A$. L'une tourne : points alignés, puis angle droit. Un point parcourt un arc sans changer l'angle. |
| 12. Transformations | tourner autour d'un point | « on multiplie $z$ directement » | Un drapeau glisse, grandit, tourne. Puis le triangle du début : $B$ tourne autour de $A$ et tombe sur $C$. |

Chaque paragraphe suit le même ordre : voir, chercher, nommer, appliquer. L'élève répond pendant le film, juste avant un résultat.

## 4. L'examen du scénario

La première version a été relue phrase par phrase à la place de l'élève. Voici ce qui l'arrêtait, et ce qui a changé.

| Ce que l'élève se dit | Changement |
|---|---|
| § 1 « Cinq choses nouvelles en cinquante secondes. » | La forme algébrique passe au § 2. Le § 1 ne garde que $i$. |
| § 2 « Je vois l'égalité, mais je ne sais pas m'en servir. » | La propriété est montrée par deux points qui se rejoignent. Trouver $x$ et $y$ revient aux exercices. |
| § 4 « Produit, conjugué et quotient d'un coup : je décroche. » | Deux paragraphes au lieu d'un. Le même rectangle sert aux deux. |
| § 8 « Pourquoi une exponentielle ? » | La notation vient **après** la règle des angles : ils s'ajoutent comme des exposants. Les deux idées tiennent dans un seul paragraphe. |
| § 9 « Linéariser, pour quoi faire ? » | La raison est dite avant le calcul : trouver une primitive. |
| § 10 « Encore de la géométrie ? » | L'équation se place ici, entre deux parties difficiles : il retrouve $\Delta$, qu'il connaît. |
| § 11 « La formule des points cocycliques est trop longue. » | Elle arrive après l'image : deux points voient le même segment sous le même angle. |
| § 12 « Pourquoi $z-\omega$ ? » | Une phrase et une image de plus : on multiplie la flèche qui part du centre, pas celle qui part de $O$. |

Ce qui reste difficile, et qui demande la fiche : les formules du conjugué d'un produit ou d'un quotient, $\sin^p x\cos^q x$ en général, la somme et le produit des racines.

## 5. Ce que couvre la leçon

| Programme officiel | § |
|---|---|
| ensemble $\mathbb C$, écriture algébrique, égalité | 1, 2 |
| représentation géométrique, affixe d'un point et d'un vecteur | 2, 3 |
| opérations, conjugué, module | 3, 4, 5, 6 |
| argument, forme trigonométrique | 7 |
| notation exponentielle, Euler, Moivre, linéarisation | 8, 9 |
| $az^2+bz+c=0$ à coefficients réels, équations qui s'y ramènent | 10 |
| angle de deux vecteurs, alignement, orthogonalité, cocyclicité | 11 |
| translation, homothétie, rotation | 12 |
| interprétation géométrique de l'opposé, du conjugué, du module, de l'argument, de la somme, du produit par un réel | 3, 5, 6, 7 |
