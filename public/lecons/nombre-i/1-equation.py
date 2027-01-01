#! description {Une droite horizontale descend sur la courbe des carrés. Ses deux points communs se rapprochent, se confondent, puis disparaissent.}
#! point K dans 0:0 -2.7:2.3 pas 0.5
class Equation(Scene):
    def construct(self):
        U, H, BASE = 1.12, 0.5, -2.2

        def lieu(x, y=0):
            return p(U * x, BASE + H * y)

        axe = Line(lieu(-5.6), lieu(5.6), color=GRIS, stroke_width=3)
        crans = VGroup(*[Line(lieu(n) + 0.09 * DOWN, lieu(n) + 0.09 * UP, color=GRIS, stroke_width=3) for n in range(-3, 4)])
        nombres = VGroup(*[lettre(str(n), 48, PALE, U * n - (0.12 if n < 0 else 0), BASE - 0.48) for n in range(-3, 4)])
        self.add(axe, crans, nombres)

        self.next_section("Portons au-dessus de chaque réel la hauteur de son carré.")
        self.add_sound("glisse 1 6 4.6")
        X = etoile(lieu(-3.2), IVOIRE, 0.12)
        tige = always_redraw(lambda: Line(X.get_center(), lieu(X.get_center()[0] / U, (X.get_center()[0] / U) ** 2), color=OR, stroke_width=4))
        trace = always_redraw(lambda: ParametricFunction(lambda u: lieu(u, u * u), t_range=[-3.2, max(-3.19, X.get_center()[0] / U)], color=OR, stroke_width=6))
        self.add(trace, tige, X)
        self.play(X.animate.move_to(lieu(3.2)), run_time=4.6, rate_func=DOUX)
        courbe = ParametricFunction(lambda u: lieu(u, u * u), t_range=[-3.2, 3.2], color=OR, stroke_width=6)
        self.remove(trace)
        self.add(courbe)
        self.play(FadeOut(tige), FadeOut(X), run_time=0.5)

        K = etoile(p(0, BASE + H * 4), CIEL, 0.14)

        def hauteur():
            return (K.get_center()[1] - BASE) / H

        def ton():
            return CORAIL if hauteur() < -0.02 else CIEL

        def niveau():
            y = K.get_center()[1]
            return Line(p(-6.3, y), p(6.3, y), color=ton(), stroke_width=5)

        def communs():
            c = hauteur()
            g = VGroup()
            if c < -0.02:
                return g
            r = np.sqrt(max(c, 0))
            for x in ([-r, r] if r > 0.06 else [0]):
                if c > 0.3:
                    g.add(DashedLine(lieu(x, c), lieu(x), color=IVOIRE, stroke_width=3, dash_length=0.13))
                g.add(etoile(lieu(x), IVOIRE, 0.12), etoile(lieu(x, c), IVOIRE, 0.09))
            return g

        self.next_section("Pour résoudre $x^2=4$, coupons la courbe à la hauteur $4$.")
        haut = ou((0, 2.55), (0, 3.2))
        demande = ecrit("x^2 = 4", 92, IVOIRE, haut)
        trait = niveau()
        self.play(Write(demande), run_time=0.9)
        self.add_sound("corde 4")
        self.play(Create(trait), run_time=1.1)
        self.wait(1.1)

        self.next_section("Deux points communs, donc deux solutions : $-2$ et $2$.")
        points = communs()
        self.add_sound("cloche 6")
        self.play(FadeIn(points), run_time=0.7)
        moins, plus = nombres[1], nombres[5]
        self.play(moins.animate.scale(1.45).set_color(IVOIRE), plus.animate.scale(1.45).set_color(IVOIRE), run_time=0.6)
        self.wait(2.0)
        croisements = always_redraw(communs)
        droite = always_redraw(niveau)
        self.remove(points, trait)
        self.add(droite, croisements)

        self.next_section("Abaissons la droite : les deux solutions se rapprochent, puis se confondent en $0$.")
        etiquette = always_redraw(lambda: ecrit(rf"x^2 = {nb(hauteur())}", 92, CORAIL if hauteur() < -0.02 else IVOIRE, haut))
        self.remove(demande)
        self.add(etiquette)
        self.add_sound("glisse 6 1 3.6")
        self.play(K.animate.move_to(p(0, BASE)), moins.animate.scale(1 / 1.45).set_color(PALE), plus.animate.scale(1 / 1.45).set_color(PALE), run_time=3.8, rate_func=DOUX)
        o = onde(lieu(0), IVOIRE)
        self.add_sound("cloche 1")
        self.play(o.animate.scale(3).set_stroke(opacity=0), run_time=0.8)
        self.remove(o)
        self.wait(0.6)

        self.next_section("Plus bas, la droite ne rencontre plus la courbe.")
        self.add_sound("grave")
        self.play(K.animate.move_to(p(0, BASE - H)), nombres.animate.shift(0.46 * DOWN), run_time=1.5, rate_func=DOUX)
        self.wait(1.9)

        self.next_section(r"\propriete{Le carré d’un réel n’est jamais négatif. L’équation $x^2=-1$ n’a aucune solution réelle.}")
        self.play(Indicate(etiquette, color=CORAIL, scale_factor=1.15), run_time=1.1)
        self.wait(4.6)
        # Les nombres restent plus bas : l'élève peut y descendre la droite sans les barrer.
        self.play(K.animate.move_to(p(0, BASE + 2 * H)), FadeIn(K), run_time=1.0, rate_func=DOUX)
        self.wait(0.2)
