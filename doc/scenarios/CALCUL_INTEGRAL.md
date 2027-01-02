# Scénario : calcul intégral

Leçon filmée `public/lecons/calcul-integral/`, 2e bac Sciences expérimentales. Un récit, onze chapitres, onze pauses, et aucune question de fin depuis le 2 janvier 2027.
Programme couvert : « Calcul intégral », les six attendus, dans l'ordre de la fiche express du chapitre.

## Les objectifs, tirés de la révision et du programme

| Attendu officiel | Ce que l'élève doit savoir faire | Chapitre |
|---|---|---|
| Intégrale à partir d'une primitive | dire ce que mesure $\int_a^b f(x)\,dx$ ; calculer $F(b)-F(a)$ ; reconnaître $u'e^u$, $\frac{u'}u$, $u'u^n$ | 1, 2, 3 |
| Linéarité, relation de Chasles | couper au bon endroit ; séparer une somme, jamais un produit | 4, 5 |
| Intégration par parties | choisir $u$ et $v'$, puis rédiger | 6 |
| Ordre, encadrement, valeur moyenne | encadrer sans primitive ; calculer et lire $\mu$ | 7, 8 |
| Aires planes | distinguer intégrale et aire ; convertir en cm² ; aire entre deux courbes | 9, 10 |
| Volume d'un solide de révolution | écrire $V=\pi\int_a^b(f(x))^2dx$ et convertir | 11 |

Restent à la fiche et aux exercices : la double intégration par parties, les suites d'intégrales, la somme et la différence avec $\cos$ et $\sin$.
Les sommes de rectangles servent seulement d'image : la définition reste celle du programme, par une primitive.

## L'élève visé

Un élève moyen, qui a 10 sur 20.

| Il sait | Il croit | Il craint |
|---|---|---|
| dériver, et retrouver une primitive usuelle | qu'une intégrale est toujours une aire | le signe $\int$ et le $dx$, dont personne ne lui a dit le sens |
| calculer l'aire d'un rectangle | que $\int fg=\int f\times\int g$ | de choisir $u$ et $v'$ |
| lire une courbe | que la moyenne est $\frac{f(a)+f(b)}2$ | les énoncés en cm² et en litres |

## Le fil

Un **vase évasé** : sa hauteur est de 4 dm, son profil est la courbe de $f(x)=e^{\frac x4}$ sur $[0\,;4]$. *Combien de litres contient-il ?*

- **Récit** : Leibniz additionne des lignes, l'IRM additionne des tranches. On promet de mesurer le vase de la même façon.
- **Chapitre 1** : l'aire sous le profil, coincée entre $6{,}81$ et $6{,}93$.
- **Chapitre 2** : une primitive donne la valeur exacte, $4e-4\approx6{,}87$.
- **Chapitre 8** : la hauteur moyenne du même profil, $e-1\approx1{,}72$.
- **Chapitre 11** : le profil tourne. Des disques s'empilent : $2\pi(e^2-1)\approx40$ litres.

Une seule idée traverse tout : **une tranche, puis une somme**. Rectangle fin, tranche coupée, tranches empilées, tranches couchées, tranche entre deux courbes, disque.

## Les chapitres

| | Chapitre | L'idée | L'erreur visée | Ce que montre l'image |
|---|---|---|---|---|
| 0 | Le S de Leibniz | additionner des tranches | | des lignes fines remplissent une courbe ; un S s'étire en $\int$ ; une IRM ; une pile de tranches ; le vase |
| 1 | Aire sous une courbe | deux sommes de rectangles se resserrent | « on ne peut pas mesurer une aire courbe » | 4 rectangles dessous, 4 dessus, puis 64 |
| 2 | Intégrale et primitive | l'aire balayée a pour dérivée la hauteur | $f(b)-f(a)$ au lieu de $F(b)-F(a)$ | un bord glisse ; une tranche de largeur $h$ s'ajoute |
| 3 | Formes à reconnaître | chercher $u'$ à côté de $u$ | oublier le coefficient | des étiquettes : en bas la fonction, en haut sa primitive |
| 4 | Relation de Chasles | couper, puis ajouter | garder une seule expression pour une valeur absolue | l'aire se coupe ; deux triangles sous $\lvert x-1\rvert$ |
| 5 | Linéarité | les hauteurs s'ajoutent, les aires aussi | séparer un produit | deux piles de tranches ; un carré partagé en deux par une courbe |
| 6 | Intégration par parties | un rectangle moins une aire connue | choisir $u=e^x$ devant $x$ | le rectangle de base $e$ et de hauteur $1$, coupé par $\ln$ |
| 7 | Intégrale et ordre | encadrer quand on ne sait pas calculer | oublier la longueur $b-a$ | la courbe entre deux rectangles, puis serrée de plus près par $e^{-x}$ |
| 8 | Valeur moyenne | même aire, hauteur constante | $\frac{f(a)+f(b)}2$ | une vague se calme |
| 9 | Aire et signe | sous l'axe, l'intégrale est négative | « intégrale = aire » | deux arches de $\sin$ ; celle du dessous se retourne |
| 10 | Aire entre deux courbes | courbe du haut moins courbe du bas | ajouter les deux, ou tenir compte de l'axe | une tranche descend avec les courbes sans changer |
| 11 | Volume d'un solide de révolution | des disques qui s'empilent | oublier le carré, ou $\pi$ | un rectangle tourne, les disques s'empilent, le vase apparaît |

## Le rôle de chaque mouvement

Une animation reste dans la leçon si elle fait comprendre une chose que l'image arrêtée ne montre pas. Sinon, elle est enlevée.

| | Ce qui bouge | Ce que l'élève comprend en le voyant | Attendu servi |
|---|---|---|---|
| 1 | les rectangles s'affinent, dessous et dessus | l'écart entre les deux sommes disparaît : l'aire est un nombre | sens de l'intégrale |
| 2 | le bord droit glisse, l'aire grandit | l'aire grandit d'autant plus vite que la courbe est haute : sa dérivée est $f$ | intégrale et primitive |
| 3 | la fonction monte vers sa primitive, puis redescend en dérivant | on vérifie une primitive en la dérivant | intégrale et primitive |
| 4 | la coupe s'ouvre, puis se referme | rien ne se perd quand on coupe | Chasles |
| 5 | les tranches de $g$ montent se poser sur celles de $f$ | les hauteurs s'ajoutent, donc les aires aussi | linéarité |
| 6 | le rectangle se partage en deux morceaux | une aire difficile est un rectangle moins une aire facile | intégration par parties |
| 7 | les deux rectangles se serrent contre la courbe | un encadrement vient du plus petit et du plus grand ; une courbe plus proche serre mieux | ordre |
| 8 | la vague se calme sans gagner ni perdre d'eau | même aire, hauteur constante : c'est la moyenne | valeur moyenne |
| 9 | l'arche du bas se retourne | la valeur absolue change le signe, pas l'aire | aires planes |
| 10 | la tranche descend avec les deux courbes | sa hauteur ne dépend que de la différence | aires planes |
| 11 | le rectangle tourne, les disques s'empilent | le rayon est $f(x)$ : l'aire du disque porte le carré | volume |

**Vitesse.** Un mouvement dure de 0,6 à 2 secondes, départ et arrivée en douceur. Après chaque idée, l'image s'arrête au moins deux secondes.

## Relu avec les yeux de cet élève

1. « $F(b)-F(a)$ » tombe du ciel dans un cours ordinaire. Ici, l'élève voit d'abord l'aire, puis sa vitesse de croissance, et la formule vient après.
2. Le $dx$ est une largeur avant d'être un signe. Il est montré sur un rectangle, au chapitre 1.
3. Les trois formes ne sont pas une liste : on y voit le même geste, dériver pour descendre, intégrer pour remonter.
4. La formule par parties a deux intégrales, un crochet et un signe moins. Le rectangle coupé par $\ln$ donne un sens à chacun.
5. Intégrale et aire sont séparées à part entière, avec $\sin$ : $0$ pour l'une, $4$ pour l'autre.
6. Le volume réutilise la tranche du premier chapitre. L'élève retrouve le vase promis et un résultat en litres, qu'il peut juger.

## Les nombres, tous recalculés

| Situation | Valeur |
|---|---|
| Quatre rectangles sous $e^{\frac x4}$ ; au-dessus | $1+e^{0{,}25}+e^{0{,}5}+e^{0{,}75}\approx6{,}05$ ; $\approx7{,}77$ |
| Soixante-quatre rectangles | $6{,}819$ et $6{,}927$ |
| $\int_0^4e^{\frac x4}dx$ ; valeur moyenne ; $\frac{f(0)+f(4)}2$ | $4e-4\approx6{,}87$ ; $e-1\approx1{,}72$ ; $\approx1{,}86$ |
| Point où la moyenne est atteinte | $c=4\ln(e-1)\approx2{,}17$ |
| $\int_0^1\frac{2x}{x^2+1}dx$ ; $\int_0^1 2xe^{x^2}dx$ | $\ln2$ ; $e-1$ |
| $\int_0^3\lvert x-1\rvert dx$ | $\frac12+2=\frac52$ |
| $K=\int_0^1\frac{e^x}{e^x+1}dx$ ; $L=\int_0^1\frac{dx}{e^x+1}$ | $\ln\frac{e+1}2\approx0{,}62$ ; $1-\ln\frac{e+1}2\approx0{,}38$ |
| $\int_1^e\ln x\,dx$ | $e-(e-1)=1$ |
| $\int_0^1e^{-x^2}dx$ | par les rectangles : entre $\frac1e\approx0{,}37$ et $1$ ; par $e^{-x}\le e^{-x^2}$ : entre $1-\frac1e\approx0{,}63$ et $1$ ; valeur réelle $\approx0{,}75$ |
| $\sin$ sur $[0\,;2\pi]$ | intégrale $0$, aire $4$ |
| $x^2-1$ sur $[0\,;2]$ | aire $\frac23+\frac43=2$ u.a. $=4$ cm² : $2$ cm sur $(Ox)$, $1$ cm sur $(Oy)$, donc $1$ u.a. $=2$ cm² |
| Entre $x+2$ et $x^2$ | de $-1$ à $2$ : $\frac{10}3+\frac76=\frac92$ |
| Le vase | $\pi\int_0^4e^{\frac x2}dx=2\pi(e^2-1)\approx40{,}1$ dm³ |

## Règles de l'image

- La fonction est bleue, ce que l'on additionne est or, la primitive est mauve. Le corail montre le résultat, ou ce qui est négatif.
- Une phrase, une image : l'objet nommé est à l'écran quand on le nomme.
- Notations de la fiche : $\int_a^bf(x)\,dx$, $\big[F(x)\big]_a^b$, $\mathcal A$, u.a., $\mu$.

## Sources

Leibniz écrit $\int$ pour *summa* dans un manuscrit daté du 29 octobre 1675, à Paris. IRM : image d'Asnaebsa, CC BY-SA 4.0, Wikimedia Commons, déjà utilisée par la fiche.
