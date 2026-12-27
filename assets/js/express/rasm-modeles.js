/* Modèles de l'atelier écrits en Rasm. Chacun est compilé, dessiné et vérifié par tests/rasm.test.mjs. */
const R = String.raw;
export const MODELES_RASM = [
  { id: 'rasm-angles', titre: 'Triangle · somme des angles', programme: R`titre "La somme des angles d'un triangle vaut un angle plat"
vue -0.9..7, -0.9..4.6
A = (2.2, 3.4)
B = (0, 0)
C = (6.2, 0)
d = parallèle((BC), A)
P = A + vecteur(-2.4, 0)
Q = A + vecteur(2.8, 0)

étape "Un triangle quelconque et ses trois angles." :
    trace ABC
    place A, B, C
    trace angle(C, B, A) rempli en bleu nommé "$\beta$" ; trace angle(A, C, B) rempli en orange nommé "$\gamma$"
étape "Par $A$, on mène la parallèle à $(BC)$." :
    trace d en gris tirets
étape "Les angles alternes-internes sont égaux." :
    trace angle(P, A, B) rempli en bleu nommé "$\beta$"
    trace angle(C, A, Q) rempli en orange nommé "$\gamma$"
bilan "$\alpha+\beta+\gamma=180°$ : les trois angles forment un angle plat." :
    trace angle(B, A, C) rempli en vert nommé "$\alpha$"` },
  { id: 'rasm-pythagore', titre: 'Triangle rectangle · trois carrés', programme: R`titre "Le carré de l'hypoténuse a l'aire des deux autres carrés réunis"
vue -4.4..8.4, -4.4..8.4
curseur a = 3 de 1 à 4 pas 0.5 "$a$"
curseur b = 4 de 1 à 4 pas 0.5 "$b$"
C = (0, 0)
A = (0, a)
B = (b, 0)
trace polygone(C, B, (b, -b), (0, -b)) rempli en bleu
trace polygone(C, A, (-a, a), (-a, 0)) rempli en vert
trace polygone(A, B, (b + a, b), (a, a + b)) rempli en orange
trace ABC épais
trace angle_droit(A, C, B)
écris "$b^2={=b^2}$" en (b/2, -b/2)
écris "$a^2={=a^2}$" en (-a/2, a/2)
écris "$c^2={=a^2 + b^2}$" en ((a + b)/2, (a + b)/2)
affiche "$a^2+b^2={=a^2 + b^2}$"
affiche "$c={=racine(a^2 + b^2)}$"` },
  { id: 'rasm-thales', titre: 'Thalès · la parallèle glisse', programme: R`titre "Une parallèle à un côté partage les deux autres dans le même rapport"
vue -0.8..7.6, -0.9..5.2
A = (2, 4.2)
B = (0, 0)
C = (6, 0)
k = 0.4
M = A + k*vecteur(A, B)
N = A + k*vecteur(A, C)
étape "$M$ est sur $[AB]$, $N$ sur $[AC]$, et $(MN)$ est parallèle à $(BC)$." :
    trace ABC
    place A, B, C
    trace MN en bleu ; place M, N en bleu
étape "La parallèle descend : les deux rapports restent égaux." :
    écris "$\frac{AM}{AB}={=AM/AB}\qquad\frac{AN}{AC}={=AN/AC}$" en (5.4, 4.6)
    k vers 0.8 pendant 3 s
bilan "$\frac{AM}{AB}=\frac{AN}{AC}=\frac{MN}{BC}$" :
    signale MN, BC` },
  { id: 'rasm-varignon', titre: 'Quadrilatère · les milieux', programme: R`titre "Les milieux d'un quadrilatère forment un parallélogramme"
vue -1..7.5, -1..5.6

mobile A = (0, 0.6)
mobile B = (6.4, 0)
mobile C = (5, 4)
mobile D = (1.2, 4.6)
I = milieu(A, B)
J = milieu(B, C)
K = milieu(C, D)
L = milieu(D, A)

étape "Un quadrilatère quelconque." :
    trace ABCD
étape "On prend le milieu de chaque côté." :
    place I, J, K, L en cascade
étape "On joint ces milieux." :
    trace IJKL en bleu rempli
étape "Chaque côté est parallèle à la même diagonale." :
    trace [AC] en gris tirets
    signale IJ, KL
bilan "$IJKL$ est un parallélogramme, quel que soit $ABCD$." :
    attends 0.4 s
guide A, B, C, D : "Déplacez un sommet."` },
  { id: 'rasm-binome', titre: 'Identité · (a+b)² en aires', programme: R`titre "Un carré découpé montre l'identité $(a+b)^2$"
vue -1..6, -1.2..5.6
curseur a = 3 de 1 à 4 pas 0.5 "$a$"
b = 4.6 - a
étape "Un carré de côté $a+b$." :
    trace rectangle((0, 0), (4.6, 4.6)) épais
    trace accolade((0, 4.6), (a, 4.6), "$a$") ; trace accolade((a, 4.6), (4.6, 4.6), "$b$")
étape "Deux carrés : $a^2$ et $b^2$." :
    trace rectangle((0, 4.6 - a), (a, 4.6)) rempli en bleu
    trace rectangle((a, 0), (4.6, b)) rempli en vert
    écris "$a^2$" en (a/2, 4.6 - a/2) ; écris "$b^2$" en (a + b/2, b/2)
étape "Il reste deux rectangles égaux." :
    trace rectangle((a, b), (4.6, 4.6)) rempli en orange ; trace rectangle((0, 0), (a, b)) rempli en orange
    écris "$ab$" en (a + b/2, b + a/2) ; écris "$ab$" en (a/2, b/2)
bilan "$(a+b)^2=a^2+2ab+b^2$" :
    attends 0.3 s` },
  { id: 'rasm-equation', titre: 'Équation · elle se transforme', programme: R`titre "Résoudre 2x + 3 = 11"
vue -3..3, -1.2..1.6
P = (0, 0.4)
E1 = texte("$2x+3=11$", P)
E2 = texte("$2x=11-3$", P)
E3 = texte("$2x=8$", P)
E4 = texte("$x=4$", P)
étape "On veut $x$ seul." :
    écris E1
étape "Le $3$ change de côté : il se soustrait." :
    transforme E1 en E2
étape "On calcule." :
    transforme E2 en E3
bilan "On partage en deux : $x=4$." :
    transforme E3 en E4
    entoure E4` },
  { id: 'rasm-homothetie', titre: 'Homothétie · longueurs et aires', programme: R`titre "Une homothétie multiplie les longueurs par k et les aires par k²"
vue -1..9, -1..6.4
curseur k = 2.4 de 0.5 à 3 pas 0.1 "$k$"
O = (0, 0)
A = (1.2, 0.3)
B = (2.8, 0.9)
C = (1.3, 1.9)
A' = homothétie(A, O, k)
B' = homothétie(B, O, k)
C' = homothétie(C, O, k)
trace demi_droite(O, A) en gris fin ; trace demi_droite(O, B) en gris fin ; trace demi_droite(O, C) en gris fin
trace polygone(A', B', C') rempli en orange
trace ABC rempli en bleu
place O, A, B, C, A', B', C'
affiche "$\dfrac{A'B'}{AB}={=distance(A', B')/distance(A, B)}$"
affiche "$\dfrac{\text{aire}'}{\text{aire}}={=k^2}$"` },
  { id: 'rasm-cos', titre: 'Cercle · angle et cosinus', programme: R`titre "Un point tourne sur le cercle ; son projeté donne le cosinus"
vue -1.7..1.9, -1.4..1.5
curseur a = 40° de 0° à 360° pas 1° "$\theta$"
O = (0, 0)
M = polaire(1, a)
H = projeté(M, droite(O, (1, 0)))
trace segment((-1.6, 0), (1.7, 0)) fléché en gris
trace segment((0, -1.3), (0, 1.35)) fléché en gris
trace cercle(O, 1)
trace vecteur(O, M) en bleu
trace MH en gris pointillés
trace OH en bleu très épais
trace angle((1, 0), O, M) nommé "$\theta$"
place M, H
affiche "$\cos\theta={=cos(a)}$"` },
  { id: 'rasm-produit-scalaire', titre: 'Produit scalaire · le projeté', programme: R`titre "Le produit scalaire se lit sur le projeté"
vue -1.4..6.4, -2..4
O = (0, 0)
A = (5, 0)
mobile B = (2.5, 3) dans -1..6, -1.8..3.8 pas 0.01 en orange sans nom
trace segment((-1.2, 0), (6.2, 0)) en gris clair fin
tikz :
    \projete[mesure,decalage=-.4,couleur=teal,sans nom]{O}{A}{B}
    \node[teal,opacity={max(0,min(1,4*abs(\Bx)-2))}] at (\Bx,-.85) {$H$};
trace vecteur(O, A) en bleu très épais
trace vecteur(O, B) en orange très épais
place O sans nom
écris "$O$" en (0, -0.85)
écris "$\vec u$" au-dessus de A en bleu
écris "$\vec v$" au-dessus de B en orange
affiche "$\vec u\cdot\vec v={=5*B.x}$"
affiche "$H$ est à droite de $O$. Le produit est positif." si B.x > 0
affiche "$H$ rejoint $O$. Le produit est nul." si B.x == 0
affiche "$H$ est à gauche de $O$. Le produit est négatif." si B.x < 0
guide B : "Déplacez la pointe orange et observez la projection verte."` },
  { id: 'rasm-cercles', titre: 'Deux cercles · l’intersection', programme: R`titre "Deux cercles se coupent, se touchent, puis se séparent"
vue -2.4..7, -2.5..2.7
curseur d = 2.5 de 0.5 à 5 pas 0.1 "$OO'$"
O = (0, 0)
O' = (d, 0)
c = cercle(O, 2)
c' = cercle(O', 1.5)
trace c, c'
place O, O'
I, J = intersection(c, c')
place I, J en bleu
trace IJ en bleu` },
  { id: 'rasm-tangente', titre: 'Dérivée · de la sécante à la tangente', programme: R`titre "La sécante tourne autour de A et devient la tangente"
repère -1..4, -1..5
f(x) = x^2/3 + 0.5
h = 2
A = sur(f, 1)
M = sur(f, 1 + h)
C = courbe(f)
trace C nommé "$C_f$"

étape "Une sécante passe par $A$ et $M$." :
    place A, M
    trace (AM) en bleu
étape "$M$ glisse vers $A$ : la droite tourne." :
    h vers 0.6 pendant 2 s
    h vers 0.02 pendant 2 s
étape "La position limite est la tangente." :
    cache M, (AM)
    trace tangente(f, 1) en orange épais
bilan "Sa pente est $f'(1)={=f'(1)}$." :
    écris "pente $\,{=f'(1)}$" en (3.2, 0.7) en orange` },
  { id: 'rasm-derivee', titre: 'Dérivée · la courbe des pentes', programme: R`titre "La dérivée enregistre la pente de la tangente, point par point"
repère -3..3.4, -3..4
f(x) = x^3/3 - x + 0.6
u = -2.2
M = sur(f, u)
P = (u, f'(u))
étape "En chaque point de la courbe, la tangente a une pente." :
    trace courbe(f, -2.4..2.5) nommé "$C_f$"
    place M en orange nommé "$M$"
    trace tangente(f, u) en orange
étape "On reporte cette pente au-dessus du même $x$." :
    trace [M P] en gris pointillés
    place P en bleu nommé "$f'(x)$"
étape "$M$ avance : les pentes dessinent une nouvelle courbe." :
    u vers 2.1 pendant 5 s
bilan "Là où $f'(x)=0$, la tangente est horizontale." :
    trace courbe(f', -2.1..2.1) en bleu nommé "$C_{f'}$"` },
  { id: 'rasm-riemann', titre: 'Intégrale · les rectangles', programme: R`titre "Des rectangles de plus en plus fins remplissent l'aire sous la courbe"
repère -1..5, -1..4
curseur n = 4 de 1 à 20 pas 1 "rectangles"
f(x) = 0.5 + 0.35x + 0.25sin(2x)
pas = 4/n
pour k de 0 à n - 1 :
    x0 = k*pas
    trace rectangle((x0, 0), (x0 + pas, f(x0))) rempli en bleu
S = 0
pour k de 0 à 19 :
    S = S + si(k < n, f(k*pas)*pas, 0)
trace courbe(f, 0..4) épais
affiche "$S_n={=S:3}$"
affiche "$\int_0^4 f(x)\,\mathrm{d}x={=intégrale(f, 0..4):3}$"` },
  { id: 'rasm-suite', titre: 'Suite · l’escalier', programme: R`titre "La suite descend l'escalier jusqu'au point fixe"
repère -0.5..5, -0.5..4
f(x) = racine(2x + 1)
étape "La courbe de $f$ et la droite $y=x$." :
    trace courbe(f, -0.4..5) en bleu nommé "$C_f$"
    trace droite((0, 0), (1, 1)) en gris tirets
x0 = 0.3
u[0] = x0
pour k de 1 à 6 :
    u[k] = f(u[k-1])
étape "De $u_n$ à $u_{n+1}$ : monter à la courbe, puis aller à la droite." :
    pour k de 0 à 5 :
        trace ligne((u[k], si(k == 0, 0, u[k])), (u[k], u[k+1]), (u[k+1], u[k+1])) en orange pendant 0.6 s
bilan "Les termes s'approchent de $\ell={=racine(f(x) - x, 1..4)}$, la solution de $f(\ell)=\ell$." :
    place intersection(courbe(f, 1..4), droite((0, 0), (1, 1))) nommé "$\ell$"` },
  { id: 'rasm-fonction-limite', titre: 'Limite · la bande', programme: R`titre "Aussi près que l'on veut : la suite entre dans la bande et n'en sort plus"
repère 0..8, 0..4 sans grille
curseur e = 0.6 de 0.15 à 1.2 pas 0.05 "$\varepsilon$"
u(n) = 2 + 1.5*(-0.75)^n
trace rectangle((0, 2 - e), (8, 2 + e)) rempli en bleu fin
trace [(0, 2), (8, 2)] en bleu tirets
pour n de 0 à 7 :
    place (n, u(n)) sans nom
    si abs(u(n) - 2) < e :
        place (n, u(n)) en bleu sans nom
affiche "à partir du rang $\,{=ent(max(0, ln(e/1.5)/ln(0.75))) + 1}$"` },
  { id: 'rasm-complexe', titre: 'Complexes · tourner', programme: R`titre "Multiplier par $e^{i\theta}$, c'est tourner de θ autour de O"
vue -3.3..3.6, -1.2..3.5
curseur t = 60° de 0° à 180° pas 5° "$\theta$"
O = (0, 0)
mobile A = (2.4, 0.8)
B = rotation(A, O, t)
trace segment((-3.2, 0), (3.4, 0)) fléché en gris
trace segment((0, -1), (0, 3.4)) fléché en gris
trace vecteur(O, A) en bleu ; trace vecteur(O, B) en orange
trace angle(A, O, B) fléché nommé "$\theta$"
trace arc(O, distance(O, A), 0°, 180°) en gris pointillés
place A nommé "$A(z)$" ; place B en orange nommé "$B$"
affiche "$z={=A.x}+{=A.y}i$"
affiche "$z_B={=B.x}+{=B.y}i$"` },
  { id: 'rasm-projectile', titre: 'Physique · la balle lancée', programme: R`titre "La vitesse horizontale reste la même ; la verticale diminue"
vue -0.8..9.4, -0.9..5.4
curseur v = 8.5 de 5 à 9 pas 0.5 "$v_0$ (m/s)"
curseur a = 55° de 20° à 75° pas 5° "$\alpha$"
g = 9.81
T = 2v*sin(a)/g
s = 0.35
x1(t) = v*cos(a)*t
y1(t) = v*sin(a)*t - g*t^2/2
étape "La balle part avec une vitesse inclinée." :
    trace segment((-0.6, 0), (9.2, 0)) fléché en gris
    trace vecteur((0, 0), (0.2*v*cos(a), 0.2*v*sin(a))) en orange nommé "$\vec v_0$"
étape "Son poids courbe la trajectoire." :
    trace paramétrée(x1, y1, 0..T) en bleu pendant 3 s
bilan "Au sommet, la vitesse est horizontale." :
    place (x1(T/2), y1(T/2)) en bleu nommé "$S$"
    trace vecteur((x1(T/2), y1(T/2)), (x1(T/2) + 0.2*v*cos(a), y1(T/2))) en orange` },
];
