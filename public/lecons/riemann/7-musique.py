#! description {L'escalier et sa courbe lisse. On met la courbe à plat : il reste des dents. Les ondes des zéros s'ajoutent une à une et redessinent ces dents, puis tout l'escalier.}
class Musique(Scene):
    def construct(self):
        L, H = (6.4, 6.0) if HAUT else (10.4, 5.4)
        O = p(-L / 2 + 0.1, -H / 2 + 0.15)
        F, E = 32.0, 1.75                       # fin de l'axe ; agrandissement de l'écart
        P = premiers(32)
        N = 760
        X = np.exp(np.linspace(np.log(1.7), np.log(F), N))
        lx = np.log(X)
        MU = ((1, 1), (2, -1), (3, -1), (5, -1), (6, 1))

        # La courbe lisse de Riemann, par la série de Gram, et ses deux petits termes de correction.
        lisse, terme = 1 + 0 * X, 1 + 0 * X
        for k in range(1, 40):
            terme = terme * lx / k
            lisse = lisse + terme / (k * zeta(complex(k + 1, 0)).real)
        lisse = lisse - 1 / lx + np.arctan(PI / lx) / PI

        def onde(g):
            """Ce que le zéro de hauteur g, et son reflet, ajoutent à la courbe lisse."""
            r = 0 * X
            for n, m in MU:
                z = complex(0.5, g) * lx / n
                r = r - 2 * m / n * np.real(np.exp(z) / z * (1 + 1 / z + 2 / z ** 2 + 6 / z ** 3))
            return r
        CLES = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 20, 50, 100, 200]
        S, somme = [0 * X], 0 * X
        for i, g in enumerate(ZEROS):
            somme = somme + onde(g)
            if i + 1 in CLES:
                S.append(somme)

        def coin(x, y):
            return O + p(x / F * L, y / 12.2 * H)

        q, n = ValueTracker(0.0), ValueTracker(0.0)     # q : 0 le dessin entier, 1 l'écart seul ; n : rang dans CLES

        def pose(x, c, d):
            """Le point d'abscisse x, à la hauteur d de la courbe lisse c."""
            k = q.get_value()
            return p(O[0] + x / F * L, interpolate(O[1] + (c + d) / 12.2 * H, E * d, k))
        A = [float(x) for x in X]
        C = [float(c) for c in lisse]
        V = []                                          # les points de l'escalier, chaque marche avec ses deux coins
        h = 0
        for x, c in zip(A, C):
            while h < len(P) and P[h] <= x:
                V += [(P[h], c, h - c), (P[h], c, h + 1 - c)]
                h += 1
            V.append((x, c, h - c))

        def melange():
            i = min(int(n.get_value()), len(S) - 2)
            return S[i] + (n.get_value() - i) * (S[i + 1] - S[i])
        clair = ValueTracker(1.0)
        marches = always_redraw(lambda: fil([pose(*v) for v in V], OR, TRAIT, clair.get_value()))
        courbe = always_redraw(lambda: fil([pose(x, c, 0) for x, c in zip(A, C)], CIEL, TRAIT))
        total = always_redraw(lambda: fil([pose(x, c, float(d)) for x, c, d in zip(A, C, melange())], CORAIL, TRAIT))
        cadre = axes(O, L + 0.5, H + 0.35)

        self.next_section("Revoici l’escalier, et sa meilleure courbe lisse, trouvée par Riemann.")
        self.add_sound("corde 5")
        self.play(FadeIn(cadre), FadeIn(marches), run_time=0.7)
        self.add_sound("corde 3")
        self.play(Create(fil([pose(x, c, 0) for x, c in zip(A, C)], CIEL, TRAIT)), run_time=1.5)
        self.remove(self.mobjects[-1])
        self.add(courbe)
        self.wait(1.6)

        self.next_section("Que reste-t-il entre les deux ? Mettons la courbe à plat, et agrandissons l’écart.")
        self.wait(1.2)
        self.add_sound("souffle 3")
        self.play(q.animate.set_value(1.0), FadeOut(cadre), run_time=2.4, rate_func=DOUX)
        self.wait(1.6)

        self.next_section(r"Chaque zéro donne une \textbf{onde}. Le premier, à la hauteur $14{,}13$, donne la plus lente.")
        self.play(clair.animate.set_value(0.4), run_time=0.4)
        self.add(total)
        self.add_sound("corde 1")
        self.play(n.animate.set_value(1.0), run_time=1.2, rate_func=DOUX)
        self.wait(3.0)

        self.next_section("Ajoutons les ondes suivantes, une par une, jusqu’à $10$.")
        for i in range(2, 11):
            self.add_sound(f"cloche {i}")
            self.play(n.animate.set_value(float(i)), run_time=0.45, rate_func=DOUX)
        self.wait(0.9)

        self.next_section("Avec $200$ ondes, elles épousent chaque marche.")
        self.add_sound("glisse 3 10 4")
        for i in range(11, 15):
            self.play(n.animate.set_value(float(i)), run_time=0.8, rate_func=DOUX)
        self.wait(1.4)

        self.next_section(r"\propriete{La courbe lisse \textbf{plus} les ondes des zéros redonne l’escalier.}")
        self.add_sound("souffle 3")
        self.play(q.animate.set_value(0.0), FadeIn(cadre), run_time=2.4, rate_func=DOUX)
        self.add_sound("accord 5")
        self.wait(2.4)

        self.next_section(r"\attention{Ce n’est plus une estimation. Avec \textbf{tous} les zéros, la formule est exacte.}")
        self.wait(4.0)
