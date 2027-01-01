#! description {Un repère de trois axes perpendiculaires, et un vecteur décomposé en trois déplacements. Une grille de neuf produits : seuls ceux de la diagonale restent. Puis deux vecteurs et leur angle droit.}
class Analytique(Scene):
    def construct(self):
        k = TOUT
        S = Espace(p(-0.9, -1.1) * k, 1.15 * k, 30, 19)
        B = Espace(p(-0.5, -1.0) * k, 2.0 * k, 60, 24)
        self.next_section(r"\definition{Une base $(\vec i\,;\vec j\,;\vec k)$ est \textbf{orthonormée} si ses vecteurs sont orthogonaux deux à deux et de norme $1$.}")
        axes = always_redraw(lambda: axes3(B, 1.65, 1.7, 1.65))
        self.add_sound("accord 2")
        self.play(FadeIn(axes), run_time=0.7)
        self.add_sound("glisse 2 5 2")
        self.play(B.az.animate.set_value(30), B.el.animate.set_value(19), run_time=2.4, rate_func=DOUX)
        I, J, K = p(1, 0, 0), p(0, 1, 0), p(0, 0, 1)
        marques = VGroup(droit3(B, ORIGIN, I, J, OR, 0.22), droit3(B, ORIGIN, J, K, OR, 0.22), droit3(B, ORIGIN, I, K, OR, 0.22))
        self.add_sound("cloche 5")
        self.play(FadeIn(marques), run_time=0.5)
        self.wait(2.4)

        x, y, z = 1.9, 2.5, 2.1
        a, b, q = p(x, 0, 0), p(x, y, 0), p(x, y, z)
        pas = [(ORIGIN, a, VIOLET, r"x\vec i", p(-0.34, 0.12)), (a, b, ROSE, r"y\vec j", p(0.0, -0.36)), (b, q, OR, r"z\vec k", p(0.44, 0))]
        self.next_section("Dire que $\\vec u$ a pour coordonnées $(x\\,;y\\,;z)$, c’est écrire : $\\vec u=x\\vec i+y\\vec j+z\\vec k$.")
        nus = axes3(S, 2.9, 3.2, 3.0, False)
        self.play(FadeOut(marques), FadeOut(axes), run_time=0.3)
        self.play(FadeIn(nus), run_time=0.4)
        for j in range(3):
            d, f, c, t, e = pas[j]
            self.add_sound(f"goutte {j + 2}")
            self.play(GrowFromPoint(fleche3(S, d, f, c), S.ici(d)), FadeIn(nom(t, c, S.ici(0.5 * (d + f)) + e, PETIT)), run_time=0.55)
        self.add_sound("cloche 5")
        self.play(FadeIn(fleche3(S, ORIGIN, q, CIEL)), FadeIn(nom(r"\vec u", CIEL, S.ici(0.55 * q) + p(-0.16, 0.36))), run_time=0.5)
        self.wait(2.6)

        # Neuf produits, six nuls.
        c = 1.42 * k
        tl = ["x", "y", "z"]
        base = [r"\vec i", r"\vec j", r"\vec k"]

        def place(i, j):
            return p((j - 0.75) * c, (0.75 - i) * c)
        cases = [[Square(side_length=c, color=GRIS, stroke_width=2, fill_color=GRIS, fill_opacity=0.04).move_to(place(i, j)) for j in range(3)] for i in range(3)]
        bords = VGroup(*[nom(tl[i] + base[i], CIEL, place(i, 0) + p(-1.1 * c, 0)) for i in range(3)], *[nom(tl[j] + "'" + base[j], VIOLET, place(0, j) + p(0, 0.78 * c)) for j in range(3)])
        prods = [[nom(tl[i] + tl[j] + "'" + base[i] + r"\!\cdot\!" + base[j], IVOIRE, place(i, j), 26) for j in range(3)] for i in range(3)]
        self.next_section("Développons $\\vec u\\cdot\\vec v$ : neuf produits. Deux vecteurs différents de la base sont orthogonaux, donc six produits sont nuls.")
        effacer(self)
        self.add_sound("souffle 2")
        self.play(*[FadeIn(cases[i][j]) for i in range(3) for j in range(3)], FadeIn(bords), run_time=0.6)
        self.add_sound("goutte 3")
        self.play(*[FadeIn(prods[i][j]) for i in range(3) for j in range(3)], run_time=0.6)
        self.wait(2.2)
        hors = [(i, j) for i in range(3) for j in range(3) if i != j]
        self.add_sound("grave")
        self.play(*[FadeOut(prods[i][j]) for i, j in hors], *[FadeIn(nom("0", GRIS, place(i, j), PETIT)) for i, j in hors], run_time=0.8)
        self.add_sound("cloche 5")
        self.play(*[cases[i][i].animate.set_fill(OR, opacity=0.28).set_stroke(OR, width=3) for i in range(3)], *[FadeOut(prods[i][i]) for i in range(3)], *[FadeIn(nom(tl[i] + tl[i] + "'", OR, place(i, i))) for i in range(3)], run_time=0.7)
        self.wait(1.9)

        self.next_section(r"\propriete{Dans une base orthonormée, avec $\vec u(x\,;y\,;z)$ et $\vec v(x'\,;y'\,;z')$ : $\vec u\cdot\vec v=xx'+yy'+zz'$.}")
        self.add_sound("accord 4")
        self.wait(5.2)

        T = Espace(p(0.1, -0.7) * k, 1.05 * k, 30, 19)
        m, n = p(1, 2, 2), p(2, -2, 1)
        self.next_section(r"\application{On donne $\vec u(1\,;2\,;2)$ et $\vec v(2\,;-2\,;1)$. Ces vecteurs sont-ils orthogonaux ?}")
        effacer(self)
        self.add_sound("goutte 3")
        self.play(FadeIn(axes3(T, 2.9, 2.8, 2.9, False)), run_time=0.5)
        self.play(FadeIn(reperage(T, m)), FadeIn(reperage(T, n)), FadeIn(VGroup(fleche3(T, ORIGIN, m, CIEL), nom(r"\vec u", CIEL, T.ici(m) + p(0.3, 0.12)))), FadeIn(VGroup(fleche3(T, ORIGIN, n, VIOLET), nom(r"\vec v", VIOLET, T.ici(n) + p(-0.3, 0.14)))), run_time=0.6)
        self.wait(2.2)
        self.next_section(r"\ligne[On a]{\vec u\cdot\vec v=1\times2+2\times(-2)+2\times1}{On multiplie les coordonnées de même rang.}")
        self.add_sound("goutte 4")
        self.wait(2.8)
        self.next_section(r"\ligne{=2-4+2=0}{}")
        self.add_sound("goutte 5")
        self.wait(1.9)
        self.next_section(r"\resultat[Donc]{$\vec u$ et $\vec v$ sont orthogonaux}{}")
        self.add_sound("accord 3")
        self.play(FadeIn(droit3(T, ORIGIN, m, n, OR, 0.4, TRAIT)), run_time=0.5)
        self.wait(1.9)
