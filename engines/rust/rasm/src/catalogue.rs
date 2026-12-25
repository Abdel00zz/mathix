//! Ce que Rasm sait faire, en une table : elle sert à l'aide du Studio, au guide, aux suggestions
//! et à la grammaire donnée aux modèles d'IA. Un essai compile chaque exemple.

pub struct Fiche {
    pub nom: &'static str,
    pub famille: &'static str,
    pub signe: &'static str,
    pub effet: &'static str,
    /// Un programme complet et court. `|` sépare les lignes.
    pub exemple: &'static str,
}
const fn f(nom: &'static str, famille: &'static str, signe: &'static str, effet: &'static str, exemple: &'static str) -> Fiche {
    Fiche { nom, famille, signe, effet, exemple }
}

pub const FONCTIONS: [Fiche; 73] = [
    f("milieu", "Points", "milieu(A, B)", "le milieu de [AB]", "A = (0,0)|B = (4,1)|M = milieu(A, B)|place A, B, M"),
    f("barycentre", "Points", "barycentre(A, 2, B, 1)", "le barycentre de points pondérés", "A = (0,0)|B = (3,0)|G = barycentre(A, 2, B, 1)|place A, B, G"),
    f("projeté", "Points", "projeté(C, (AB))", "le projeté orthogonal d’un point sur une droite", "A = (0,0)|B = (4,0)|C = (1,3)|H = projeté(C, (AB))|trace ABC, CH"),
    f("symétrique", "Points", "symétrique(A, O) ou symétrique(A, d)", "le symétrique par rapport à un point ou à une droite", "A = (1,1)|O = (2,0)|B = symétrique(A, O)|place A, O, B"),
    f("translaté", "Points", "translaté(A, vecteur(B, C))", "l’image par une translation", "A = (0,0)|B = (1,1)|C = (3,1)|D = translaté(A, vecteur(B, C))|place A, B, C, D"),
    f("rotation", "Points", "rotation(A, O, 60°)", "l’image par une rotation de centre O", "O = (0,0)|A = (2,0)|B = rotation(A, O, 60°)|trace OAB"),
    f("homothétie", "Points", "homothétie(A, O, k)", "l’image par une homothétie de centre O", "O = (0,0)|A = (1,1)|B = homothétie(A, O, 2)|place O, A, B"),
    f("polaire", "Points", "polaire(r, 30°) ou polaire(r, 30°, O)", "un point donné par sa distance et son angle", "A = polaire(2, 30°)|place A"),
    f("intersection", "Points", "I = intersection(d, e) ; P, Q = intersection(d, c)", "les points communs à deux droites, à une droite et un cercle, ou à deux cercles", "c = cercle((0,0), 2)|d = droite((-3,1), (3,1))|P, Q = intersection(d, c)|trace c, d|place P, Q"),
    f("centre", "Points", "centre(c)", "le centre d’un cercle ou d’un polygone", "c = circonscrit((0,0), (4,0), (1,3))|O = centre(c)|trace c|place O"),
    f("gravité", "Points", "gravité(A, B, C)", "le centre de gravité", "A = (0,0)|B = (4,0)|C = (1,3)|G = gravité(A, B, C)|trace ABC|place G"),
    f("orthocentre", "Points", "orthocentre(A, B, C)", "le point commun des hauteurs", "A = (0,0)|B = (4,0)|C = (1,3)|H = orthocentre(A, B, C)|trace ABC|place H"),
    f("sur", "Points", "sur(C, x) ou sur([AB], 0.3)", "le point d’une courbe d’abscisse x, ou à la fraction donnée d’un segment", "f(x) = x^2/2|C = courbe(f, -2..2)|M = sur(C, 1)|trace C|place M"),
    f("segment", "Traits", "segment(A, B) ou [AB]", "un segment", "A = (0,0)|B = (3,1)|trace [AB]"),
    f("droite", "Traits", "droite(A, B) ou (AB)", "une droite ; elle traverse toute la figure", "vue -1..4, -1..3|A = (0,0)|B = (2,1)|trace (AB)"),
    f("demi_droite", "Traits", "demi_droite(A, B) ou [AB)", "une demi-droite d’origine A", "vue -1..4, -1..3|A = (0,0)|B = (2,1)|trace [AB)"),
    f("vecteur", "Traits", "vecteur(A, B) ou vecteur(x, y)", "un vecteur ; il s’ajoute à un point et se multiplie par un nombre", "A = (0,0)|u = vecteur(A, (2,1))|B = A + 2*u|trace u en bleu|place B"),
    f("parallèle", "Traits", "parallèle(d, M)", "la parallèle à d passant par M", "A = (0,0)|B = (3,1)|M = (1,2)|trace [AB], parallèle((AB), M)"),
    f("perpendiculaire", "Traits", "perpendiculaire(d, M)", "la perpendiculaire à d passant par M", "A = (0,0)|B = (3,1)|M = (1,2)|trace [AB], perpendiculaire((AB), M)"),
    f("médiatrice", "Traits", "médiatrice(A, B)", "la médiatrice de [AB]", "A = (0,0)|B = (3,1)|trace [AB], médiatrice(A, B)"),
    f("bissectrice", "Traits", "bissectrice(A, O, B)", "la bissectrice de l’angle AOB, depuis O", "A = (3,0)|O = (0,0)|B = (1,2)|trace [OA], [OB], bissectrice(A, O, B)"),
    f("hauteur", "Traits", "hauteur(C, A, B)", "le segment qui descend de C, perpendiculaire à (AB)", "A = (0,0)|B = (4,0)|C = (1,3)|trace ABC, hauteur(C, A, B)"),
    f("médiane", "Traits", "médiane(C, A, B)", "le segment de C au milieu de [AB]", "A = (0,0)|B = (4,0)|C = (1,3)|trace ABC, médiane(C, A, B)"),
    f("tangente", "Traits", "tangente(f, a) ou tangente(c, M)", "la tangente à une courbe en l’abscisse a, ou à un cercle en M", "repère -3..3, -1..4|f(x) = x^2/2|trace courbe(f)|trace tangente(f, 1) en bleu"),
    f("ligne", "Traits", "ligne(A, B, C)", "une ligne brisée ouverte", "trace ligne((0,0), (1,2), (3,1))"),
    f("cercle", "Formes", "cercle(O, 2) ou cercle(O, A)", "un cercle : centre et rayon, ou centre et point", "O = (0,0)|trace cercle(O, 2)"),
    f("arc", "Formes", "arc(O, r, 0°, 90°)", "un arc de cercle", "trace arc((0,0), 2, 0°, 90°)"),
    f("ellipse", "Formes", "ellipse(O, a, b)", "une ellipse de demi-axes a et b", "trace ellipse((0,0), 3, 1.5)"),
    f("circonscrit", "Formes", "circonscrit(A, B, C)", "le cercle qui passe par trois points", "A = (0,0)|B = (4,0)|C = (1,3)|trace ABC, circonscrit(A, B, C)"),
    f("inscrit", "Formes", "inscrit(A, B, C)", "le cercle tangent aux trois côtés", "A = (0,0)|B = (4,0)|C = (1,3)|trace ABC, inscrit(A, B, C)"),
    f("polygone", "Formes", "polygone(A, B, C, …) ou ABC", "un polygone", "A = (0,0)|B = (4,0)|C = (1,3)|trace ABC rempli en bleu"),
    f("rectangle", "Formes", "rectangle(A, C)", "le rectangle de sommets opposés A et C", "trace rectangle((0,0), (4,2)) rempli"),
    f("carré", "Formes", "carré(A, B)", "le carré de côté [AB], à gauche de A vers B", "A = (0,0)|B = (2,0)|trace carré(A, B)"),
    f("régulier", "Formes", "régulier(O, r, n)", "un polygone régulier à n côtés", "trace régulier((0,0), 2, 6)"),
    f("angle", "Codages", "angle(A, O, B)", "l’angle AOB marqué d’un arc ; « nommé » lui donne une étiquette", "A = (3,0)|O = (0,0)|B = (1,2)|trace [OA], [OB], angle(A, O, B) nommé \"$\\alpha$\""),
    f("angle_droit", "Codages", "angle_droit(A, O, B)", "le petit carré d’un angle droit", "A = (3,0)|O = (0,0)|B = (0,2)|trace [OA], [OB], angle_droit(A, O, B)"),
    f("égaux", "Codages", "égaux([AB], [CD]) ou égaux([AB], [CD], traits=2)", "les traits qui codent des longueurs égales", "A = (0,0)|B = (2,0)|C = (4,0)|trace [AC], égaux([AB], [BC])"),
    f("accolade", "Codages", "accolade(A, B, \"$n$ termes\")", "une accolade avec son texte, du côté gauche de A vers B", "trace accolade((0,0), (4,0), \"$a+b$\")"),
    f("cote", "Codages", "cote(A, B, \"4 cm\")", "une cote : une flèche double et sa mesure", "A = (0,0)|B = (4,0)|trace [AB], cote(A, B, \"$4$ cm\")"),
    f("texte", "Textes", "texte(\"$x^2$\", (1, 2))", "un texte placé ; « écris » le fait apparaître", "F = texte(\"$x^2+1$\", (0, 0))|écris F"),
    f("courbe", "Courbes", "courbe(f) ou courbe(f, -2..3)", "la courbe d’une fonction", "repère -3..3, -2..4|f(x) = x^2 - 1|trace courbe(f) en bleu"),
    f("paramétrée", "Courbes", "paramétrée(x, y, a..b) avec x(t) et y(t)", "une courbe paramétrée", "x1(t) = 2cos(t)|y1(t) = sin(2t)|trace paramétrée(x1, y1, 0..2pi)"),
    f("aire", "Courbes", "aire(f, a..b), aire(f, g, a..b) ou aire(A, B, C)", "la surface sous une courbe ou entre deux courbes ; avec des points, la mesure de l’aire", "repère -1..4, -1..4|f(x) = 1 + x/2|trace aire(f, 0..3) en bleu|trace courbe(f)"),
    f("dérivée", "Calculs", "dérivée(f) ou dérivée(f, a)", "la fonction dérivée, calculée exactement", "repère -3..3, -3..3|f(x) = x^2/2|g = dérivée(f)|trace courbe(f), courbe(g)"),
    f("intégrale", "Calculs", "intégrale(f, a..b)", "la valeur de l’intégrale", "f(x) = x^2|écris \"${=intégrale(f, 0..3)}$\" en (0,0)"),
    f("racine", "Calculs", "racine(x) ou racine(f, a..b)", "la racine carrée ; avec une fonction, la solution de f(x) = 0 entre a et b", "f(x) = x^2 - 2|a = racine(f, 0..2)|écris \"${=a:3}$\" en (0,0)"),
    f("distance", "Calculs", "distance(A, B) ou AB", "une longueur", "A = (0,0)|B = (3,4)|écris \"$AB={=AB}$\" en (1,1)"),
    f("mesure", "Calculs", "mesure(A, O, B)", "la mesure de l’angle AOB ; degrés(…) l’écrit en degrés", "A = (3,0)|O = (0,0)|B = (1,2)|écris \"${=degrés(mesure(A, O, B)):0}°$\" en (1,1)"),
    f("degrés", "Calculs", "degrés(a)", "un angle écrit en degrés", "écris \"${=degrés(pi/3)}°$\" en (0,0)"),
    f("aléa", "Calculs", "aléa(k)", "un nombre entre 0 et 1, toujours le même pour le même k", "pour k de 1 à 5 :|    place (aléa(k)*4, aléa(k+9)*3) sans nom"),
    f("si", "Calculs", "si(condition, a, b)", "a quand la condition est vraie, b sinon", "f(x) = si(x < 0, 0, x)|repère -3..3, -1..3|trace courbe(f)"),
    f("sin", "Calculs", "sin(x), cos(x), tan(x)", "x en radians, ou en degrés avec le signe : sin(30°)", "écris \"${=sin(30°)}$\" en (0,0)"),
    f("cos", "Calculs", "cos(x)", "le cosinus", "écris \"${=cos(60°)}$\" en (0,0)"),
    f("tan", "Calculs", "tan(x)", "la tangente", "écris \"${=tan(45°)}$\" en (0,0)"),
    f("arcsin", "Calculs", "arcsin(x), arccos(x), arctan(x)", "les fonctions réciproques, en radians", "écris \"${=degrés(arctan(1))}$\" en (0,0)"),
    f("arccos", "Calculs", "arccos(x)", "la réciproque du cosinus", "écris \"${=degrés(arccos(0.5))}$\" en (0,0)"),
    f("arctan", "Calculs", "arctan(x)", "la réciproque de la tangente", "écris \"${=degrés(arctan(1))}$\" en (0,0)"),
    f("exp", "Calculs", "exp(x)", "l’exponentielle", "écris \"${=exp(1)}$\" en (0,0)"),
    f("ln", "Calculs", "ln(x)", "le logarithme népérien", "écris \"${=ln(2)}$\" en (0,0)"),
    f("log", "Calculs", "log(x)", "le logarithme décimal", "écris \"${=log(1000)}$\" en (0,0)"),
    f("ch", "Calculs", "ch(x), sh(x), th(x)", "les fonctions hyperboliques", "écris \"${=ch(0)}$\" en (0,0)"),
    f("sh", "Calculs", "sh(x)", "le sinus hyperbolique", "écris \"${=sh(0)}$\" en (0,0)"),
    f("th", "Calculs", "th(x)", "la tangente hyperbolique", "écris \"${=th(0)}$\" en (0,0)"),
    f("abs", "Calculs", "abs(x)", "la valeur absolue", "écris \"${=abs(-3)}$\" en (0,0)"),
    f("cubique", "Calculs", "cubique(x)", "la racine cubique", "écris \"${=cubique(8)}$\" en (0,0)"),
    f("ent", "Calculs", "ent(x)", "la partie entière", "écris \"${=ent(2.7)}$\" en (0,0)"),
    f("arrondi", "Calculs", "arrondi(x)", "l’entier le plus proche", "écris \"${=arrondi(2.7)}$\" en (0,0)"),
    f("signe", "Calculs", "signe(x)", "−1, 0 ou 1", "écris \"${=signe(-4)}$\" en (0,0)"),
    f("min", "Calculs", "min(a, b, …), max(a, b, …)", "le plus petit, le plus grand", "écris \"${=min(2, 5)}$\" en (0,0)"),
    f("max", "Calculs", "max(a, b, …)", "le plus grand", "écris \"${=max(2, 5)}$\" en (0,0)"),
    f("reste", "Calculs", "reste(a, n)", "le reste de la division de a par n", "écris \"${=reste(17, 5)}$\" en (0,0)"),
    f("pgcd", "Calculs", "pgcd(a, b)", "le plus grand diviseur commun", "écris \"${=pgcd(12, 18)}$\" en (0,0)"),
    f("fact", "Calculs", "fact(n)", "la factorielle", "écris \"${=fact(5)}$\" en (0,0)"),
];

/// Les arguments d'un schéma : `t` un texte, `p` un point, `n` un nombre, `r` un intervalle, `f` une fonction de x, `F` une fonction de x et y. `?` : facultatif.
pub struct Schema {
    pub nom: &'static str,
    pub cmd: &'static str,
    pub args: &'static str,
    pub options: &'static str,
    pub effet: &'static str,
    pub exemple: &'static str,
}
impl Schema {
    /// Il se construit geste après geste avec « avance S à n ».
    pub fn avance(&self) -> bool {
        self.options.split(',').any(|o| o == "avance")
    }
}
const fn s(nom: &'static str, cmd: &'static str, args: &'static str, options: &'static str, effet: &'static str, exemple: &'static str) -> Schema {
    Schema { nom, cmd, args, options, effet, exemple }
}

pub const SCHEMAS: [Schema; 40] = [
    s("balance", "balance", "tt", "penche,largeur", "une équation sur une balance", "S = balance(\"$2x+3$\", \"$11$\", penche=0.4)|montre S"),
    s("bande", "bande", "t", "largeur,hauteur,pris,total,valeur,avance", "une fraction, un partage", "S = bande(\"5\", pris=2, total=\"$60$ DH\")|étape \"On partage.\" :|    avance S à 5"),
    s("sauts", "sauts", "ntt?", "hauteur,nom,texte,avance", "des additions sur la droite graduée", "S = sauts(0, \"3\", \"4\")|montre S"),
    s("pente", "pente", "pn", "dx,noms,avance", "le coefficient directeur", "S = pente((0,1), 2)|montre S"),
    s("triangle_rectangle", "trianglerectangle", "nn", "noms,angle,marque,cotes,mots,avance", "cosinus, sinus, tangente", "S = triangle_rectangle(4, 3, noms=\"A,B,C\", marque=\"cos\")|montre S"),
    s("projection", "projete", "ppp", "nom,mesure,avance,sans nom", "le projeté orthogonal, geste par geste", "S = projection((0,0), (4,0), (1,3))|montre S"),
    s("chasles", "chasles", "t", "noms,avance,sans somme", "une somme de vecteurs", "S = chasles(\"(0,0),(2,1),(3,0)\", noms=\"A,B,C\")|montre S"),
    s("lecture", "lecture", "fn", "noms,avance", "l’image d’un nombre", "f(x) = x^2/2|repère -1..3, -1..4|trace courbe(f)|S = lecture(f, 2)|montre S"),
    s("antécédents", "antecedents", "frn", "nom,noms,solution,avance", "f(x) = k et f(x) ≤ k", "f(x) = x^2 - 1|repère -3..3, -2..4|trace courbe(f)|S = antécédents(f, -2..2, 1)|montre S"),
    s("tableau_signes", "tableausignes", "tt", "produit,variable,avance,largeur,colonne,hauteur,bornes", "la règle des signes", "S = tableau_signes(\"$-2$,$1$\", \"$x+2$/-0+|+, $x-1$/-|-0+\", produit=\"$P(x)$\")|montre S"),
    s("dichotomie", "dichotomie", "fr", "etapes,bas,ecart,avance", "l’encadrement d’une solution", "f(x) = x^2 - 2|S = dichotomie(f, 1..2)|montre S"),
    s("arbre", "arbre", "t", "largeur,hauteur,avance,nom,racine", "un arbre de probabilités", "S = arbre(\"$A$:$0{,}3$,$B$:$0{,}7$\")|montre S"),
    s("chaîne", "chaine", "t", "vertical,ecart,avance,boite", "un programme de calcul", "S = chaîne(\"$x$/$\\times 3$/$\\div 3$,$3x$\")|montre S"),
    s("venn", "venn", "tt", "region,univers,rayon,ecart", "un diagramme d’ensembles", "S = venn(\"$A$\", \"$B$\", region=\"inter\")|montre S"),
    s("cercle_trigo", "cercletrigo", "n", "rayon,valeurs,nom", "le cercle trigonométrique ; l’angle en degrés", "S = cercle_trigo(60)|montre S"),
    s("droite_graduée", "droitegraduee", "r", "nom,sans valeurs,marge", "une droite graduée", "S = droite_graduée(-4..4)|montre S"),
    s("intervalle", "intervalle", "t", "limites,hauteur", "un intervalle sur la droite graduée", "montre droite_graduée(-4..4)|montre intervalle(\"[-2;3[\")"),
    s("barres", "barres", "t", "avance,marque,hauteur,largeur,ecart,max,sans valeurs,decimales", "un diagramme en barres", "S = barres(\"A/3, B/5, C/2\", marque=2)|montre S"),
    s("camembert", "pie", "t", "radius,text,color,rotate,explode,avance", "un diagramme circulaire", "S = camembert(\"45/Maths, 55/Autres\")|montre S"),
    s("moustache", "moustache", "t", "hauteur,sans valeurs", "une boîte à moustaches", "S = moustache(\"2,4,5,7,10\")|montre S"),
    s("produit_aire", "modeleaire", "tt", "", "un produit lu comme une aire", "S = produit_aire(\"$a$,$b$\", \"$c$,$d$\")|montre S"),
    s("escalier", "escalier", "frn", "termes,avance,nom,sans noms", "une suite u(n+1) = f(u(n))", "f(x) = racine(x+2)|repère -1..4, -1..4|S = escalier(f, 0..3, 0.4, termes=5)|montre S"),
    s("rectangles", "rectangles", "fr", "n,cote,avance,sans courbe", "l’aire approchée par des rectangles", "f(x) = x^2/5 + 1|repère -1..5, -1..5|S = rectangles(f, 0..4, n=8)|montre S"),
    s("racines_unité", "racinesunite", "n", "module,argument,avance,nom,sans noms", "les solutions de zⁿ = a", "S = racines_unité(5)|montre S"),
    s("implicite", "implicite", "Frr", "finesse,avance", "la courbe F(x, y) = 0", "F(x, y) = x^2 + y^2 - 4|S = implicite(F, -3..3, -3..3)|montre S"),
    s("région", "region", "Frr", "finesse", "là où F(x, y) > 0 ; « rempli en bleu » choisit la couleur", "F(x, y) = 4 - x^2 - y^2|S = région(F, -3..3, -3..3)|montre S"),
    s("champ", "champ", "trr", "pente,taille", "un champ de vecteurs", "S = champ(\"-\\y,\\x\", -2..2, -2..2)|montre S"),
    s("table_loi", "tableloi", "tt", "nom,modulo,classes,marque,diagonale,ligne,colonne,cote,avance", "la table d’une loi", "S = table_loi(\"0,1,2,3,4\", \"\\x*\\y\", modulo=5)|montre S"),
    s("horloge", "horloge", "n", "pas,fois,depart,rayon,classes,avance,centre", "le calcul modulo n", "S = horloge(7, pas=3)|montre S"),
    s("crible", "crible", "n", "colonnes,cote,avance", "le crible d’Ératosthène", "S = crible(30)|montre S"),
    s("treillis", "treillis", "n", "etiquette,marque,avance,largeur,hauteur", "les diviseurs d’un nombre", "S = treillis(60)|montre S"),
    s("euclide", "pavage", "nn", "largeur,avance,sans valeurs", "l’algorithme d’Euclide en carrés", "S = euclide(21, 6)|montre S"),
    s("produit_matrices", "produitmatrices", "tt", "case,avance,cote,jusque", "un produit de matrices", "S = produit_matrices(\"1,2;3,4\", \"5,6;7,8\")|montre S"),
    s("application", "application", "ttt", "depart,arrivee,nom,marque,ecart,avance", "une application entre deux ensembles", "S = application(\"1,2,3\", \"a,b\", \"1/1,2/1,3/2\")|montre S"),
    s("ressort", "ressort", "pp", "spires,largeur,bouts", "un ressort entre deux points", "montre ressort((0,0), (3,0))"),
    s("support", "support", "pp", "pas,epaisseur", "un sol ou un mur", "montre support((0,0), (4,0))"),
    s("forces", "forces", "pt", "echelle,avance", "les forces sur un objet", "montre forces((0,0), \"(0,-1.5)/$\\vec P$, (0,1.5)/$\\vec R$\")"),
    s("réfraction", "refraction", "n", "n1,n2,avance,largeur,hauteur,sans angles,milieux", "un rayon qui change de milieu", "montre réfraction(40, n1=1, n2=1.33)"),
    s("lentille", "lentille", "nnn", "avance,largeur,hauteur,noms", "l’image donnée par une lentille", "montre lentille(1.5, -3, 1)"),
    s("solide", "solide", "t", "arete,dims,rayon,rayon haut,petit rayon,hauteur,cotes,sommets,etiquettes,coupe,garde,patron,cachees,fill,tour,elevation", "un solide de l’espace ; « tour » et « élévation » règlent la vue", "montre solide(\"cube\", arete=2, tour=30, élévation=20)"),
];

/// Tous les noms de fonctions et de schémas.
pub fn noms() -> impl Iterator<Item = &'static str> {
    FONCTIONS.iter().map(|f| f.nom).chain(SCHEMAS.iter().map(|s| s.nom))
}
