#! description {Un triangle dessiné sur une feuille quadrillée semble rectangle. Puis une flèche part du centre et tourne : un arc doré mesure sa direction, dans un sens puis dans l'autre.}
#! point M dans -3:3 -3:3 pas 1
class Direction(Scene):
    def construct(self):
        k = 1.0  # l’élève tire un point sur ce dessin : même échelle sur tous les écrans
        # Le problème : trois points, et un angle que l'œil croit droit.
        O = p(-2, -2) * k
        A, B, C = O + k * p(1, 1), O + k * p(4, 2), O + k * p(0, 4)
        papier = feuille(O, -1, 5, -1, 5, k)
        u, v = unite(B - A), unite(C - A)
        cotes = VGroup(segment(B, C, GRIS, CONSTRUIT), segment(A, B, CIEL, FORT), segment(A, C, VIOLET, FORT))
        sommets = VGroup(*[VGroup(point(q, IVOIRE), nom(t, IVOIRE, q + d)) for q, t, d in ((A, "A", p(-0.1, -0.34)), (B, "B", p(0.33, 0.04)), (C, "C", p(0.3, 0.24)))])

        self.next_section("Ce triangle semble rectangle en $A$. Comment le prouver par le calcul ?")
        self.play(FadeIn(papier), run_time=0.6)
        self.add_sound("goutte 3")
        self.play(FadeIn(plein([A, B, C], CIEL, 0.16).couche("aire")), FadeIn(cotes), FadeIn(sommets), run_time=0.9)
        self.wait(0.6)
        self.add_sound("cloche 3")
        self.play(FadeIn(angle_droit(A, u, v, MAUVE, 0.34)), FadeIn(nom("?", MAUVE, A + 0.66 * (u + v), 44)), run_time=0.6)
        self.wait(2.6)

        # L'outil : la direction d'une seule flèche.
        O, R = ORIGIN, 2.55 * k
        a, r = ValueTracker(40 * D), ValueTracker(R)

        def ici():
            return polaire(r.get_value(), a.get_value(), O)
        plan = feuille(O, -3, 3, -3, 3, k, vecteurs=True, cote=1)
        bras = always_redraw(lambda: VGroup(fleche(O, ici(), CIEL, FORT), point(ici())))
        z = always_redraw(lambda: nom("M(z)", CORAIL, ici() + p(0.55, 0.24)))
        self.next_section("Apprenons d’abord à mesurer une direction. Un nombre $z$ donne une flèche.")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.5)
        self.play(FadeIn(plan), run_time=0.6)
        self.add_sound("goutte 4")
        self.play(FadeIn(bras), FadeIn(z), run_time=0.7)
        self.wait(2.9)

        self.next_section("Sa longueur est le module. À elle seule, elle laisse tout un cercle.")
        cercle = Circle(radius=R, color=CIEL, stroke_width=CONSTRUIT, stroke_opacity=0.8).move_to(O).rotate(40 * D, about_point=O)
        module = nom("|z|", CIEL, polaire(0.62 * R, 40 * D, O) + 0.34 * normale(polaire(1, 40 * D)))
        self.add_sound("cloche 4")
        self.play(FadeIn(module), run_time=0.4)
        self.play(Create(cercle), run_time=1.7, rate_func=DOUX)
        self.wait(2.4)

        self.next_section(r"\definition{Un \textbf{argument} de $z\neq 0$ est une mesure de l’angle orienté $(\vec e_1\,;\overrightarrow{OM})$.}")
        arcs = always_redraw(lambda: angle(O, 1.3 * k, 0, a.get_value()))
        theta = always_redraw(lambda: nom(r"\theta", OR, polaire(1.58 * k, 0.5 * a.get_value(), O), 38))
        self.add_sound("cloche 5")
        self.play(FadeIn(arcs), FadeIn(theta), FadeOut(module), cercle.animate.set_stroke(opacity=0.35), run_time=0.7)
        self.wait(1.3)
        self.add_sound("glisse 3 6 2")
        self.play(a.animate.set_value(148 * D), run_time=2.2, rate_func=DOUX)
        self.wait(2.2)

        self.next_section("On tourne dans le sens direct : l’angle est positif. Dans l’autre sens, il est négatif.")
        self.add_sound("glisse 6 2 2")
        self.play(a.animate.set_value(50 * D), run_time=1.3, rate_func=DOUX)
        self.play(a.animate.set_value(-55 * D), run_time=1.9, rate_func=DOUX)
        self.add_sound("goutte 2")
        self.wait(2.2)

        self.next_section(r"\attention{Le nombre $0$ n’a \textbf{pas d’argument} : sa flèche n’a pas de direction.}")
        self.add_sound("glisse 6 1 2")
        self.play(r.animate.set_value(0.02), FadeOut(cercle), FadeOut(z), run_time=1.7, rate_func=DOUX)
        self.add_sound("grave")
        self.play(FadeOut(arcs), FadeOut(theta), run_time=0.5)
        self.wait(2.2)

        # Pour la question : un point à placer.
        self.remove(bras)
        M = Dot(p(2, 1) * k, radius=0.14, color=CORAIL).set_z_index(6)
        self.play(FadeIn(always_redraw(lambda: fleche(ORIGIN, M.get_center(), CIEL, FORT))), FadeIn(M), run_time=0.4)
        self.wait(0.2)
