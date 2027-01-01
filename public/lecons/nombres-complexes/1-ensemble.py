#! description {Deux sommets d'un triangle équilatéral sont sur un quadrillage, le troisième manque. Puis, sur la droite des réels, une flèche fait un demi-tour en deux quarts de tour : entre les deux, elle montre un nombre hors de la droite.}
class Ensemble(Scene):
    def construct(self):
        k = TOUT
        # L'énigme de toute la leçon : un point que le quadrillage ne donne pas.
        U, O = 1.15 * k, p(-1.75, -1.75) * k
        A, B, C = equilateral(O, U)
        papier = feuille(O, -1, 4, -1, 4, U)
        ab = segment(A, B, IVOIRE, TRAIT)

        self.next_section("$A$ et $B$ sont deux sommets d’un triangle équilatéral. Où est exactement le troisième ?")
        self.play(FadeIn(papier), run_time=0.6)
        self.add_sound("goutte 3")
        self.play(FadeIn(ab), FadeIn(lettre("A", IVOIRE, A, p(0.06, -0.36))), FadeIn(lettre("B", IVOIRE, B, p(0.32, 0.14))), run_time=0.7)
        self.wait(0.5)
        self.add_sound("cloche 3")
        self.play(FadeIn(tirets(A, C)), FadeIn(tirets(B, C)), FadeIn(nom("?", MAUVE, C + p(0, 0.42), 46)), run_time=0.6)
        self.wait(2.8)

        self.next_section("Il faut faire tourner $B$ autour de $A$. Cherchons donc des nombres qui font tourner.")
        t, a, r = ValueTracker(0.02), 45 * D, np.linalg.norm(B - A)
        bras = always_redraw(lambda: VGroup(fleche(A, polaire(r, a + t.get_value(), A), CIEL, FORT), arc(A, 0.95 * k, a, a + t.get_value())))
        self.add(bras)
        self.add_sound("glisse 2 5 2")
        self.play(t.animate.set_value(60 * D), run_time=2.0, rate_func=DOUX)
        self.wait(2.2)

        # La droite des réels : ce que l'élève sait déjà.
        R = 2.5 * k
        s = ValueTracker(0.0)
        droite = VGroup(segment(p(-3.6, 0) * k, p(3.5, 0) * k, GRIS, CONSTRUIT), tete(p(3.6, 0) * k, RIGHT, GRIS, 0.2), point(ORIGIN, GRIS, 0.06), nom("0", GRIS, p(-0.24, -0.32), PETIT))
        un = VGroup(point(p(R, 0), IVOIRE, 0.08), nom("1", IVOIRE, p(R + 0.32, -0.34)))
        moins = VGroup(point(p(-R, 0), IVOIRE, 0.08), nom("-1", IVOIRE, p(-R - 0.44, -0.34)))
        aiguille = always_redraw(lambda: fleche(ORIGIN, polaire(R, s.get_value()), CIEL, FORT))
        self.next_section("Sur la droite des réels, multiplier $1$ par $-1$ fait faire un demi-tour.")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.5)
        self.play(FadeIn(droite), FadeIn(un), FadeIn(aiguille), run_time=0.6)
        self.wait(0.5)
        tour = Arc(radius=R, start_angle=0, angle=PI, color=GRIS, stroke_width=CONSTRUIT)
        self.add_sound("glisse 1 6 2")
        self.play(Create(tour), s.animate.set_value(PI), run_time=2.0, rate_func=DOUX)
        self.play(FadeIn(moins), run_time=0.3)
        self.wait(1.3)

        self.next_section("Quel mouvement, fait deux fois de suite, donnerait ce demi-tour ?")
        self.play(s.animate.set_value(0), run_time=0.9, rate_func=DOUX)
        m = VGroup(arc(ORIGIN, R, 0.05, PI / 2 - 0.05, OR, FORT, 0.3), arc(ORIGIN, R, PI / 2 + 0.05, PI - 0.05, OR, FORT, 0.3))
        q = VGroup(nom("?", OR, polaire(R + 0.5, PI / 4), 46), nom("?", OR, polaire(R + 0.5, 3 * PI / 4), 46))
        self.add_sound("cloche 3")
        self.play(FadeIn(m[0]), FadeIn(q[0]), run_time=0.4)
        self.add_sound("cloche 5")
        self.play(FadeIn(m[1]), FadeIn(q[1]), run_time=0.4)
        self.wait(2.6)

        self.next_section("Un quart de tour. La flèche s’arrête alors hors de la droite : aucun réel n’est là.")
        self.play(FadeOut(q), FadeOut(m[1]), run_time=0.3)
        self.add_sound("glisse 1 4 1.6")
        self.play(s.animate.set_value(PI / 2), run_time=1.6, rate_func=DOUX)
        self.add_sound("cloche 6")
        self.play(FadeIn(point(p(0, R))), run_time=0.3)
        self.wait(2.4)

        self.next_section(r"\definition{On note \textbf{$i$} ce nouveau nombre. Il vérifie : $i^2=-1$.}")
        self.play(FadeIn(nom("i", CORAIL, p(0.3, R + 0.3), 42)), run_time=0.5)
        self.wait(0.8)
        self.add_sound("glisse 4 7 1.6")
        self.play(FadeIn(m[1]), s.animate.set_value(PI), run_time=1.6, rate_func=DOUX)
        self.add_sound("accord 4")
        self.wait(2.8)

        self.next_section("Dans l’autre sens, deux quarts de tour mènent aussi à $-1$. Donc $(-i)^2=-1$.")
        autre = VGroup(arc(ORIGIN, R, -0.05, -PI / 2 + 0.05, VIOLET, FORT, 0.3), arc(ORIGIN, R, -PI / 2 - 0.05, -PI + 0.05, VIOLET, FORT, 0.3))
        t.set_value(0)
        self.add_sound("glisse 4 2 1.4")
        self.play(FadeIn(autre[0]), s.animate.set_value(-PI / 2), run_time=1.4, rate_func=DOUX)
        self.play(FadeIn(point(p(0, -R), VIOLET)), FadeIn(nom("-i", VIOLET, p(0.42, -R - 0.3), 42)), run_time=0.3)
        self.add_sound("glisse 2 5 1.4")
        self.play(FadeIn(autre[1]), s.animate.set_value(-PI), run_time=1.4, rate_func=DOUX)
        self.wait(2.0)
