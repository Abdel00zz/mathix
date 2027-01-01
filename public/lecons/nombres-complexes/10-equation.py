#! description {En haut, une parabole ; en bas, le plan complexe avec les solutions de l'équation. La parabole monte : les deux solutions se rejoignent sur l'axe réel, puis le quittent, symétriques l'une de l'autre.}
class Equation(Scene):
    def construct(self):
        k = TOUT
        U, v = 0.8 * k, 0.42 * k
        H, O = p(-U, 0.55 * k), p(-U, -1.65 * k)  # l'origine du graphique, et celle du plan complexe : les deux axes réels sont alignés
        c = ValueTracker(0.44)

        def parabole():
            w = np.sqrt(7.0 - c.get_value())
            return VMobject(stroke_color=CIEL, stroke_width=FORT, fill_opacity=0).set_points_as_corners([H + p(U * (1 + w * x), v * (w * w * x * x + c.get_value() - 1)) for x in np.linspace(-1, 1, 60)])

        def racines():
            d = 1 - c.get_value()
            e = np.sqrt(abs(d))
            return [(1 - e, 0), (1 + e, 0)] if d >= 0 else [(1, -e), (1, e)]
        haut = VGroup(segment(H + p(-1.7 * U, 0), H + p(3.7 * U, 0), GRIS, 2.4), tete(H + p(3.85 * U, 0), RIGHT, GRIS, 0.19), segment(H + p(0, -0.35), H + p(0, 2.7 * k), GRIS, 2.4), tete(H + p(0, 2.82 * k), UP, GRIS, 0.19))
        bas = VGroup(feuille(O, -1.5, 3.5, -2, 2, U), segment(O + p(U, -0.08), O + p(U, 0.08), GRIS, CONSTRUIT), nom("1", GRIS, O + p(U + 0.24, -0.28), PETIT))
        courbe = always_redraw(parabole)

        def points():
            g = VGroup()
            for (x, y) in racines():
                if y == 0:
                    g.add(tirets(H + p(U * x, 0), O + p(U * x, 0)), point(H + p(U * x, 0), CIEL, 0.08))
                g.add(point(O + U * p(x, y)))
            return g
        sol = always_redraw(points)

        self.next_section("Cette parabole coupe l’axe deux fois : l’équation a deux solutions réelles, placées en dessous.")
        self.play(FadeIn(haut), run_time=0.5)
        self.add_sound("corde 3")
        self.play(FadeIn(courbe), run_time=0.7)
        self.wait(0.9)
        self.add_sound("goutte 4")
        self.play(FadeIn(bas), FadeIn(sol), run_time=0.7)
        self.wait(2.0)

        self.next_section("La parabole monte. Les solutions se rejoignent, puis quittent l’axe réel : elles restent symétriques.")
        self.add_sound("glisse 2 4 1.6")
        self.play(c.animate.set_value(1), run_time=1.6, rate_func=DOUX)
        self.add_sound("cloche 4")
        self.wait(0.8)
        self.add_sound("glisse 4 7 2.2")
        self.play(c.animate.set_value(5), run_time=2.4, rate_func=DOUX)
        self.wait(1.5)

        self.next_section(r"\propriete{Si $\Delta<0$, il y a deux solutions \textbf{conjuguées} : $z_1=\dfrac{-b-i\sqrt{-\Delta}}{2a}\quad\text{et}\quad z_2=\bar z_1$.}")
        self.add_sound("accord 4")
        z1, z2 = O + U * p(1, -2), O + U * p(1, 2)
        self.play(FadeIn(tirets(z1, z2)), FadeIn(nom("z_1", CORAIL, z1 + p(0.38, 0.0))), FadeIn(nom("z_2", CORAIL, z2 + p(0.38, 0.0))), run_time=0.6)
        self.wait(4.8)

        self.next_section(r"\attention{On n’écrit \textbf{jamais} $\sqrt{-16}$. On écrit : $-16=(4i)^2$.}")
        self.add_sound("grave")
        self.wait(4.0)

        self.next_section(r"\application{Résoudre dans $\mathbb C$ l’équation $z^2-2z+5=0$.}")
        self.add_sound("goutte 3")
        self.wait(2.6)
        self.next_section(r"\ligne[On a]{\Delta=4-20=-16=(4i)^2}{Le discriminant est négatif : la parabole ne coupe pas l’axe.}")
        self.add_sound("goutte 3")
        self.wait(2.8)
        self.next_section(r"\ligne[Alors]{z_1=\dfrac{2-4i}{2}=1-2i}{}")
        self.add_sound("goutte 4")
        self.play(FadeIn(VGroup(tirets(z1, O + U * p(0, -2)), graduation(O, p(0, -2 * U), "-2i", sous=False))), run_time=0.5)
        self.wait(1.9)
        self.next_section(r"\ligne[et]{z_2=\bar z_1=1+2i}{L’autre solution est son conjugué.}")
        self.add_sound("goutte 5")
        self.play(FadeIn(VGroup(tirets(z2, O + U * p(0, 2)), graduation(O, p(0, 2 * U), "2i", sous=False))), run_time=0.5)
        self.wait(1.9)
        self.next_section(r"\resultat[Donc]{S=\{1-2i\,;\,1+2i\}}{}")
        self.add_sound("accord 3")
        self.wait(2.4)
