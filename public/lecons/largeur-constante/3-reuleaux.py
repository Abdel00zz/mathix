#! description {Sur un triangle équilatéral ABC de côté a, trois arcs de rayon a sont tracés, chacun centré en un sommet. Deux droites parallèles serrent la figure et tournent : leur distance reste a.}
#! point M dans -2.6:2.6 -2.2:2.4
class Reuleaux(Scene):
    def construct(self):
        a = 3.3
        c = p(0, -0.2)
        S = sommets(a, 3, c)
        noms = ["A", "B", "C"]
        lettres = VGroup(*[lettre(noms[k], 50, IVOIRE, S[k] + 0.42 * vers(PI / 2 + k * TAU / 3)) for k in range(3)])
        points = VGroup(*[Dot(s, radius=0.08, color=IVOIRE).couche("point") for s in S])
        triangle = Polygon(*S, color=GRIS, stroke_width=APPUI, fill_opacity=0).couche("axes")

        def arc(k, couleur=CIEL, epaisseur=CONTOUR):
            """L'arc centré au sommet k, du sommet k+1 au sommet k+2."""
            return Arc(radius=a, start_angle=PI / 2 + k * TAU / 3 + PI - PI / 6, angle=PI / 3, arc_center=S[k], color=couleur, stroke_width=epaisseur).couche("courbe")

        self.next_section("Partons d’un triangle équilatéral $ABC$, de côté $a$.")
        self.play(Create(triangle), run_time=1.1)
        # Au-delà de l'arc, la lettre ne rencontre jamais la branche du compas.
        fleche = a * (1 - np.cos(PI / 6))
        cote = lettre("a", 52, OR, (S[0] + S[1]) / 2 + (fleche + 0.4) * vers(5 * PI / 6))
        self.play(FadeIn(points, lettres, cote), run_time=0.6)
        self.wait(1.4)

        def trace(k, dure):
            debut = PI / 2 + k * TAU / 3 + PI - PI / 6
            t = ValueTracker(0)
            branche = always_redraw(lambda: Line(S[k], S[k] + a * vers(debut + t.get_value()), color=OR, stroke_width=MESURE))
            fait = always_redraw(lambda: Arc(radius=a, start_angle=debut, angle=max(t.get_value(), 0.001), arc_center=S[k], color=CIEL, stroke_width=CONTOUR).couche("courbe"))
            self.add(branche, fait)
            self.add_sound("glisse 2 5 " + str(dure))
            self.play(t.animate.set_value(PI / 3), run_time=dure, rate_func=DOUX)
            self.remove(branche, fait)
            self.add(arc(k))

        self.next_section("Un arc de centre $A$ va de $B$ à $C$. Tous ses points sont à la distance $a$ de $A$.")
        trace(0, 3.0)
        self.wait(1.4)

        self.next_section("On recommence avec $B$, puis avec $C$.")
        trace(1, 1.5)
        trace(2, 1.5)
        self.wait(0.5)

        self.next_section(r"\definition{\textbf{Triangle de Reuleaux} : trois arcs de rayon $a$, centrés aux sommets d’un triangle équilatéral de côté $a$.}")
        # Le contour existe déjà, le fond seul se révèle.
        r = figure(a, CIEL, 3, c, w=0).couche("aire")
        self.play(FadeIn(r), run_time=0.8)
        self.wait(4.0)

        self.next_section("Serrons-le. Une droite passe par un sommet, l’autre touche l’arc opposé.")
        t = ValueTracker(0)

        def serre():
            w = PI / 2 + t.get_value()
            return etau(c, w, appui(w, a), appui(w + PI, a), 2.55 if not HAUT else 2.4)

        def rayon():
            """Le segment qui joint le sommet touché et l'arc opposé : toujours un rayon."""
            w = PI / 2 + t.get_value()
            haut = abs(ecart(w, TAU / 3)) <= PI / 6 + 1e-9
            v = w if haut else w + PI
            k = int(np.round((v - PI / 2) / (TAU / 3))) % 3
            return VGroup(Line(S[k], S[k] - a * vers(v), color=OR, stroke_width=MESURE), Dot(S[k], radius=0.1, color=OR), Dot(S[k] - a * vers(v), radius=0.1, color=OR)).couche("point")

        e = always_redraw(serre)
        q = always_redraw(rayon)
        self.play(FadeOut(cote, lettres), FadeIn(e), run_time=0.6)
        self.play(FadeIn(q), run_time=0.4)
        self.wait(0.8)
        self.add_sound("glisse 2 6 5")
        self.play(t.animate.set_value(TAU / 3), run_time=5.0, rate_func=DOUX)
        self.wait(0.4)

        self.next_section(r"\propriete{La distance entre elles est toujours un rayon. La largeur est constante, égale à \textbf{$a$}.}")
        self.add_sound("accord 4")
        self.play(t.animate.set_value(TAU), run_time=5.6, rate_func=DOUX)
        self.wait(0.4)
        # L'arc AB passe en or au-dessus des deux autres arcs, les sommets restent visibles.
        M = etoile(c, IVOIRE, 0.14)
        self.play(FadeOut(e, q), FadeIn(lettres, arc(2, OR, 6).couche("objet")), run_time=0.5)
        self.play(GrowFromCenter(M), run_time=0.4)
