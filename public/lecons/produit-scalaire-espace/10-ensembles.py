#! description {Un carré découpé explique comment retrouver un carré parfait. Une sphère rapetisse jusqu'à un point, puis disparaît. Enfin, un point voit un segment sous un angle droit et décrit une sphère.}
class Ensembles(Scene):
    def construct(self):
        k = TOUT
        # Un carré de côté x : on retire deux bandes, et le coin deux fois.
        c, u = 4.0 * k, 0.95 * k
        x0, y0 = -2.0 * k, -2.0 * k
        grand = case(x0, y0, c, c, IVOIRE, 0.07)
        petit = case(x0, y0 + u, c - u, c - u, CIEL, 0.3)
        b1, b2, coin = case(x0 + c - u, y0, u, c, VIOLET, 0.3), case(x0, y0, c, u, VIOLET, 0.3), case(x0 + c - u, y0, u, u, OR, 0.45)

        def mesure(a, b, tex, couleur, ecart):
            """Une longueur, avec ses deux butées : de a à b, le nom du côté de ecart."""
            d = 0.13 * unite(ecart)
            return VGroup(Line(a, b, color=couleur, stroke_width=GUIDE), Line(a - d, a + d, color=couleur, stroke_width=GUIDE), Line(b - d, b + d, color=couleur, stroke_width=GUIDE), nom(tex, couleur, 0.5 * (a + b) + ecart))
        haut, droite = y0 + c + 0.3, x0 + c + 0.3
        self.next_section("Ce grand carré a pour côté $x$. On lui retire deux bandes d’aire $x$ : le coin est alors retiré deux fois.")
        self.add_sound("goutte 3")
        self.play(FadeIn(grand), FadeIn(mesure(p(x0, haut), p(x0 + c, haut), "x", IVOIRE, p(0, 0.34))), run_time=0.6)
        self.wait(0.7)
        self.add_sound("goutte 4")
        self.play(FadeIn(b1), FadeIn(mesure(p(x0 + c - u, y0 - 0.3), p(x0 + c, y0 - 0.3), "1", VIOLET, p(0, -0.34))), run_time=0.6)
        self.wait(0.6)
        self.add_sound("goutte 5")
        self.play(FadeIn(b2), FadeIn(mesure(p(droite, y0), p(droite, y0 + u), "1", VIOLET, p(0.32, 0))), run_time=0.6)
        self.wait(0.5)
        self.add_sound("cloche 4")
        self.play(FadeIn(coin), run_time=0.5)
        self.wait(2.6)
        self.next_section("Il reste donc le carré bleu, moins ce coin : $x^2-2x=(x-1)^2-1$.")
        self.add_sound("accord 2")
        self.play(FadeOut(b1), FadeOut(b2), FadeIn(petit), FadeIn(nom("(x-1)^2", IVOIRE, petit.get_center())), FadeIn(nom("-1", IVOIRE, coin.get_center())), run_time=0.8)
        self.wait(4.0)

        S = Espace(p(0, 0), 0.72 * k, 24, 20)
        I, J = p(1, 0, 0), p(0, 1, 0)
        r = ValueTracker(3.0)

        def forme():
            q = r.get_value()
            g = VGroup()
            if q > 0.05:
                g.add(boule(S, ORIGIN, q, CORAIL), cercle3(S, ORIGIN, I, J, q, CORAIL, CONSTRUIT, derriere_boule(S, ORIGIN, q), 0.55))
            return g
        self.next_section(r"\application{Quels sont les points $M(x\,;y\,;z)$ tels que $x^2+y^2+z^2-2x+4y-6z+5=0$ ?}")
        self.add_sound("goutte 3")
        self.wait(3.2)

        def reste(x, tex, n):
            """Un carré parfait, et le coin de côté n qu'il faut retirer."""
            a, b = 1.75 * k, 0.33 * k * n
            g = case(x - a / 2, 0.15 * k, a, a, CIEL, 0.3)
            q = case(x - b / 2, -0.35 * k - b, b, b, OR, 0.45)
            return VGroup(g, nom(tex, IVOIRE, g.get_center(), PETIT)), VGroup(q, nom(f"-{n * n}", OR, p(x + b / 2 + 0.36, -0.35 * k - b / 2), PETIT))
        trois = [reste(-2.15 * k, "(x-1)^2", 1), reste(0, "(y+2)^2", 2), reste(2.15 * k, "(z-3)^2", 3)]
        self.next_section(r"\ligne[On a]{(x-1)^2-1+(y+2)^2-4+(z-3)^2-9+5=0}{On fait paraître trois carrés.}")
        effacer(self)
        for i in range(3):
            self.add_sound(f"goutte {i + 3}")
            self.play(FadeIn(trois[i][0]), FadeIn(trois[i][1]), run_time=0.45)
        self.wait(2.4)
        self.next_section(r"\ligne[Donc]{(x-1)^2+(y+2)^2+(z-3)^2=9}{Un, plus quatre, plus neuf, moins cinq.}")
        self.add_sound("goutte 5")
        self.play(*[FadeOut(q) for _, q in trois], run_time=0.5)
        self.wait(2.6)
        vue = always_redraw(forme)
        centre = VGroup(point(S.ici(ORIGIN), IVOIRE), nom(r"\Omega", IVOIRE, S.ici(ORIGIN) + p(-0.3, -0.2)))
        bout = 3 * unite(p(0.1, 1, 0.5))
        trait = VGroup(droite3(S, ORIGIN, bout, OR, TRAIT), nom("3", OR, S.ici(0.5 * bout) + p(-0.06, 0.32)))
        self.next_section(r"\resultat{C’est la sphère de centre $\Omega(1\,;-2\,;3)$ et de rayon $3$}{}")
        effacer(self)
        self.add_sound("accord 3")
        self.play(FadeIn(vue), FadeIn(trait), FadeIn(centre), run_time=0.7)
        self.wait(2.6)

        self.next_section("Quand le nombre de droite diminue, la sphère rapetisse : nul, il reste un point ; négatif, il ne reste rien.")
        self.play(FadeOut(trait), run_time=0.3)
        self.add_sound("glisse 5 2 2.2")
        self.play(r.animate.set_value(0.0), run_time=2.4, rate_func=DOUX)
        self.add_sound("goutte 2")
        self.wait(1.4)
        self.play(FadeOut(centre), run_time=0.6)
        self.wait(1.3)

        # Voir un segment sous un angle droit.
        T = Espace(p(0, 0), 1.2 * k, 24, 20)
        d = unite(p(-0.35, 1, 0.25))
        A, B = -2 * d, 2 * d
        f1 = unite(vect(d, p(0, 0, 1)))
        f2 = vect(f1, d)
        t, s = ValueTracker(0.9), ValueTracker(1.9)

        def M():
            return 2 * (np.cos(t.get_value()) * d + np.sin(t.get_value()) * (np.cos(s.get_value()) * f1 + np.sin(s.get_value()) * f2))

        def voit():
            m = M()
            return VGroup(fleche3(T, m, A, CIEL), fleche3(T, m, B, VIOLET), droit3(T, m, A - m, B - m, OR, 0.34, TRAIT), lettre3(T, "M", CORAIL, m, 0.38 * unite(T.ici(m))))
        seg = VGroup(droite3(T, A, B, GRIS, CONSTRUIT), lettre3(T, "A", IVOIRE, A, p(-0.32, -0.1)), lettre3(T, "B", IVOIRE, B, p(0.32, 0.1)))
        self.next_section("De $M$, on voit $[AB]$ sous un angle droit : $\\overrightarrow{MA}\\cdot\\overrightarrow{MB}=0$. Où peut aller $M$ ?")
        self.add_sound("corde 3")
        self.play(FadeIn(seg), run_time=0.5)
        vif = always_redraw(voit)
        self.play(FadeIn(vif), run_time=0.5)
        self.add_sound("glisse 2 5 2.6")
        self.play(t.animate.set_value(1.9), s.animate.set_value(0.9), run_time=2.8, rate_func=DOUX)
        self.wait(0.8)
        self.next_section(r"\propriete{L’ensemble des points $M$ tels que $\overrightarrow{MA}\cdot\overrightarrow{MB}=0$ est la \textbf{sphère de diamètre} $[AB]$.}")
        self.add_sound("accord 4")
        self.play(FadeIn(boule(T, ORIGIN, 2, CORAIL)), run_time=0.7)
        self.bring_to_front(seg, vif)
        self.play(t.animate.set_value(1.1), s.animate.set_value(1.7), run_time=2.4, rate_func=DOUX)
        self.wait(2.2)
