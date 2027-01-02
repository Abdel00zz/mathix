#! description {Trois tuiles, 12, 15 et 30 : les deux premières fusionnent en 3, puis 3 et 30 donnent 3. Trois droites graduées se retrouvent en 60. Un triangle relie 6, 10 et 15 : chaque paire a un diviseur commun, mais les trois ensemble n'ont que 1. Des bonds de 6, de 10 et de 15 mènent à 1.}
class Plusieurs(Scene):
    def construct(self):
        self.next_section("Comment trouver le PGCD de trois nombres, comme $12$, $15$ et $30$ ?")
        X = [-2.3, 0, 2.3]
        T = [tuile(n, CIEL, p(x, 1.5), 1.3, 1.1, 58) for n, x in zip((12, 15, 30), X)]
        self.add_sound("corde 3")
        self.play(*[FadeIn(t, shift=0.2 * UP) for t in T], run_time=0.7)
        quoi = mystere(OR, p(0, -0.9), 72)
        self.play(FadeIn(quoi), run_time=0.4)
        self.wait(2.3)

        self.next_section(r"\propriete{On avance deux par deux : $a\wedge b\wedge c=(a\wedge b)\wedge c$. De même pour le PPCM.}")
        d = p(-1.15, -0.3)
        trois = tuile(3, OR, d, 1.3, 1.1, 58, 0.34)
        bras = lien
        self.play(FadeOut(quoi), FadeIn(bras(p(X[0], 1.5), d)), FadeIn(bras(p(X[1], 1.5), d)), run_time=0.4)
        self.add_sound("glisse 1 4 0.9")
        self.play(FadeIn(trois, scale=0.6), run_time=0.7, rate_func=VIF)
        e = p(0.6, -2.1)
        self.play(FadeIn(bras(d, e)), FadeIn(bras(p(X[2], 1.5), e)), run_time=0.4)
        self.add_sound("accord 4")
        self.play(FadeIn(tuile(3, OR, e, 1.3, 1.1, 58, 0.34), scale=0.6), run_time=0.7, rate_func=VIF)
        self.wait(2.2)

        self.next_section(r"\application{$12\wedge15\wedge30=$ \textbf{$3$}. Les multiples se retrouvent en $60$ : $12\vee15\vee30=$ \textbf{$60$}.}")
        self.play(*[FadeOut(o) for o in self.mobjects], run_time=0.3)
        u, x0, H = 0.105, -2.95, (1.9, 0, -1.9)
        for n, h, c in zip((12, 15, 30), H, (CIEL, OR, MAUVE)):
            self.add(axe(0, 60, x0, u, h, n, (0, n, 60)), signe(str(n), p(-3.55, h), 40, c))
        self.add_sound("glisse 1 6 1.8")
        for i in range(5):
            self.play(*[Create(saut(p(x0 + i * n * u, h), p(x0 + (i + 1) * n * u, h), c, 0.42, marge=0.17 if (i + 1) * n == 60 else 0.0)) for n, h, c in zip((12, 15, 30), H, (CIEL, OR, MAUVE)) if (i + 1) * n <= 60], run_time=0.4, rate_func=DOUX)
        self.add_sound("cloche 8")
        self.play(*[FadeIn(point(p(x0 + 60 * u, h), CORAIL, 0.13)) for h in H], run_time=0.4)
        self.wait(2.4)

        self.next_section(r"\definition{Des entiers sont premiers entre eux \textbf{dans leur ensemble} quand leur PGCD vaut $1$.}")
        self.play(*[FadeOut(o) for o in self.mobjects], run_time=0.3)
        S = [polaire(2.15, a, p(0, -0.35)) for a in (PI / 2, PI / 2 + TAU / 3, PI / 2 + 2 * TAU / 3)]
        nombres, paires = (6, 10, 15), ((0, 1, 2), (1, 2, 5), (0, 2, 3))
        aretes = VGroup(*[segment(S[i], S[j], GRIS, TRAIT) for i, j, _ in paires])
        sommets = VGroup(*[VGroup(Circle(radius=0.56, color=CIEL, stroke_width=CONSTRUIT, fill_color=NUIT, fill_opacity=1), Circle(radius=0.56, color=CIEL, stroke_width=CONSTRUIT, fill_color=CIEL, fill_opacity=0.2), MathTex(str(n), font_size=50, color=IVOIRE)).move_to(q).set_z_index(4) for n, q in zip(nombres, S)])
        self.add_sound("corde 4")
        self.play(FadeIn(aretes), FadeIn(sommets), run_time=0.7)
        self.add_sound("accord 4")
        self.play(FadeIn(tuile(1, OR, p(0, -0.35), 0.9, 0.9, 54, 0.34), scale=0.6), run_time=0.6, rate_func=VIF)
        self.wait(3.0)

        self.next_section(r"\attention{Cela ne veut pas dire « deux à deux » : ici, $6\wedge10=2$, $10\wedge15=5$ et $6\wedge15=3$.}")
        self.add_sound("grave")
        ext = [p(-0.5, 0.25), p(0, -0.52), p(0.5, 0.25)]
        self.play(aretes.animate.set_color(CORAIL), *[FadeIn(nom(str(g), CORAIL, (S[i] + S[j]) / 2 + w, 42)) for (i, j, g), w in zip(((0, 1, 2), (1, 2, 5), (0, 2, 3)), ext)], run_time=0.7)
        self.wait(3.8)

        self.next_section(r"\propriete{\textbf{Bézout} : $a\wedge b\wedge c=1$ si, et seulement si, l’équation $au+bv+cw=1$ a des solutions entières.}")
        self.play(*[FadeOut(o) for o in self.mobjects], run_time=0.3)
        u, x0 = 0.37, -3.05
        P = lambda n: p(x0 + n * u, 0)
        self.play(FadeIn(axe(0, 17, x0, u, 0, 1, (0, 6, 16))), run_time=0.4)
        for a, b, c, h, n, s in ((0, 6, CIEL, 0.55, "+6", 3), (6, 16, OR, 0.8, "+10", 5), (16, 1, MAUVE, -0.95, "-15", 1)):
            self.add_sound("glisse %d %d 0.7" % (s, s + 2))
            self.play(Create(saut(P(a), P(b), c, h, FORT, marge=0.19 if b == 1 else 0.0)), FadeIn(nom(n, c, (P(a) + P(b)) / 2 + p(0, h + (0.34 if h > 0 else -0.34)), 40)), run_time=0.7, rate_func=DOUX)
        self.add_sound("cloche 8")
        self.play(FadeIn(point(P(1), CORAIL, 0.14)), FadeIn(nom("1", CORAIL, P(1) + p(-0.08, -0.44), 40)), run_time=0.3)
        self.wait(2.6)

        self.next_section(r"\attention{Pour trois nombres, PGCD fois PPCM ne donne plus le produit : $1\times30\neq6\times10\times15$.}")
        self.play(*[FadeOut(o) for o in self.mobjects], run_time=0.3)
        V = VGroup(tuile(r"1\times30=30", OR, p(0, 1.0), 3.6, 1.15, 56, 0.3), tuile(r"6\times10\times15=900", CIEL, p(0, -1.0), 5.0, 1.15, 56))
        self.add_sound("grave")
        self.play(FadeIn(V), run_time=0.6)
        self.play(FadeIn(signe(r"\neq", p(0, 0), 60, CORAIL)), run_time=0.3)
        self.wait(3.4)
