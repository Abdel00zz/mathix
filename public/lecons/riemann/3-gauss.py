#! description {Dix barres comptent les nombres premiers de chaque centaine. Une courbe bleue passe à leur hauteur. Son aire grandit et donne presque la hauteur de l'escalier.}
class Gauss(Scene):
    def construct(self):
        L, H = (6.4, 5.6) if HAUT else (10.4, 5.2)
        O = p(-L / 2 + 0.15, -H / 2 + 0.05)
        P = premiers(1000)
        T = [sum(1 for n in P if 100 * i < n <= 100 * i + 100) for i in range(10)]   # 25, 21, 16, 16, 17, 14, 16, 14, 15, 14

        def b(x, y):
            """Repère des barres : y compte les nombres premiers d'une centaine."""
            return O + p(x / 1000 * L, y / 31 * H)

        def e(x, y):
            """Repère de l'escalier."""
            return O + p(x / 1000 * L, y / 186 * H)
        cadre = axes(O, L + 0.45, H + 0.3)
        barres = VGroup(*[plein([b(100 * i + 7, 0), b(100 * i + 7, n), b(100 * i + 93, n), b(100 * i + 93, 0)], OR, 0.42) for i, n in enumerate(T)])
        nombres = VGroup(*[nom(str(n), OR, b(100 * i + 50, 0) + p(0, 0.36), PETIT) for i, n in enumerate(T)])
        bornes = VGroup(*[nom(t, GRIS, b(x, 0) - p(0, 0.34), PETIT) for t, x in ((r"100", 100), (r"500", 500), (r"1\,000", 1000))])

        self.next_section("Comptons les nombres premiers de chaque centaine. Ils deviennent peu à peu plus rares.")
        self.add_sound("glisse 7 3 3")
        self.play(FadeIn(cadre), FadeIn(bornes), run_time=0.5)
        self.play(LaggedStart(*[AnimationGroup(GrowFromEdge(x, DOWN), FadeIn(n)) for x, n in zip(barres, nombres)], lag_ratio=0.35), run_time=3.0)
        self.wait(1.8)

        X = np.linspace(28, 1000, 220)
        densite = fil([b(t, 100 / np.log(t)) for t in X], CIEL, FORT)
        self.next_section(r"\propriete{Près de $x$, environ \textbf{un entier sur} $\ln x$ est premier.}")
        self.add_sound("corde 4")
        self.play(Create(densite), run_time=1.8)
        self.wait(3.2)

        self.next_section(r"\application{Vers $1\,000$, $\ln x$ vaut presque $7$ : environ un entier sur sept.}")
        self.play(*[barres[i].animate.set_opacity(0.14) for i in range(9)], *[nombres[i].animate.set_opacity(0.2) for i in range(9)], run_time=0.5)
        self.add_sound("goutte 4")
        self.play(Indicate(nombres[9], scale_factor=1.4, color=OR), run_time=0.9)
        self.wait(2.8)

        # L'aire : chaque bande d'un entier de large pèse 1/ln t.
        fin = ValueTracker(2.0)

        def remplie():
            x = fin.get_value()
            A = np.linspace(28, max(28.5, x), 120)
            return plein([b(2, 0), b(2, 30), b(28, 30)] + [b(t, 100 / np.log(t)) for t in A] + [b(A[-1], 0)], CIEL, 0.24) if x > 28 else plein([b(2, 0), b(2, 30), b(x, 30), b(x, 0)], CIEL, 0.24)
        aire = always_redraw(remplie)
        self.next_section(r"\propriete{L’\textbf{aire} sous la courbe les ajoute toutes : $\pi(x)\approx\displaystyle\int_2^{x}\dfrac{dt}{\ln t}$.}")
        self.play(FadeOut(barres), FadeOut(nombres), run_time=0.4)
        self.add(aire)
        self.add_sound("glisse 2 7 3")
        self.play(fin.animate.set_value(1000.0), run_time=3.2, rate_func=DOUX)
        self.wait(2.4)

        # La même aire, portée en hauteur, à côté de l'escalier.
        G, s = [(2.0, 0.0)], 0.0
        for i in range(1, 400):
            t, u = 2 + 998 * ((i - 1) / 399) ** 1.6, 2 + 998 * (i / 399) ** 1.6
            s += (u - t) * (1 / np.log(t) + 4 / np.log((t + u) / 2) + 1 / np.log(u)) / 6
            G.append((u, s))
        lisse = fil([e(x, y) for x, y in G], CIEL, TRAIT)
        marches = fil([e(x, y) for x, y in escalier(P, 1000)], OR, TRAIT)
        self.next_section(r"Jusqu’à $1\,000$, l’aire donne environ $177$. L’escalier compte $168$ marches.")
        self.play(FadeOut(aire), FadeOut(densite), run_time=0.4)
        self.add_sound("corde 3")
        self.play(Create(lisse), run_time=1.4, rate_func=DOUX)
        a = nom("177", CIEL, e(1000, 177) + p(-0.62, 0.32), NOM)
        self.play(FadeIn(a), run_time=0.3)
        self.add_sound("corde 5")
        self.play(Create(marches), run_time=1.6, rate_func=DOUX)
        self.play(FadeIn(nom("168", OR, e(1000, 168) + p(-0.3, -0.62), NOM)), run_time=0.3)
        self.wait(1.8)

        ecart = plein([e(x, y) for x, y in G] + [e(x, y) for x, y in reversed(escalier(P, 1000))], CORAIL, 0.55)
        self.next_section(r"\attention{Ce n’est qu’une \textbf{estimation}. L’écart est petit, mais que cache-t-il ?}")
        self.add_sound("goutte 2")
        self.play(FadeIn(ecart), run_time=0.9)
        self.wait(3.2)
