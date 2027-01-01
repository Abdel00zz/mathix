#! description {Chaque entier fait de 2 et de 3 a une seule case. Chaque case devient un rectangle d'aire un sur n au carré. Ensemble, ils remplissent un grand rectangle : la somme est un produit.}
class Euler(Scene):
    def construct(self):
        k = 0.66 if HAUT else 1.0
        c, h = 1.35 * k, 0.95 * k
        O = p(-2.5 * c, h)

        def case(a, b):
            return O + p((a + 0.5) * c, -b * h)
        T = {(a, b): nom(str(2 ** a * 3 ** b), IVOIRE, case(a, b), 38) for a in range(6) for b in range(4)}
        haut = VGroup(*[nom(r"2^{%d}" % a if a > 1 else ("2" if a else "1"), CIEL, case(a, -1), NOM) for a in range(6)])
        cote = VGroup(*[nom(r"3^{%d}" % b if b > 1 else ("3" if b else "1"), VIOLET, case(-1, b), NOM) for b in range(4)])
        regles = VGroup(segment(O + p(0, 1.5 * h), O + p(0, -3.5 * h), GRIS, GUIDE, 0.5), segment(O + p(-c, 0.5 * h), O + p(6 * c, 0.5 * h), GRIS, GUIDE, 0.5))

        self.next_section(r"En multipliant des $2$ et des $3$, on fabrique des entiers. $12=2^2\times3$.")
        self.play(FadeIn(regles), FadeIn(haut), FadeIn(cote), run_time=0.6)
        self.wait(1.0)
        guide = VGroup(plein([case(2, -1) + p(-0.46 * c, 0.46 * h), case(2, -1) + p(0.46 * c, 0.46 * h), case(2, 1) + p(0.46 * c, -0.46 * h), case(2, 1) + p(-0.46 * c, -0.46 * h)], CIEL, 0.16),
                       plein([case(-1, 1) + p(-0.46 * c, 0.46 * h), case(2, 1) + p(0.46 * c, 0.46 * h), case(2, 1) + p(0.46 * c, -0.46 * h), case(-1, 1) + p(-0.46 * c, -0.46 * h)], VIOLET, 0.16))
        self.add_sound("corde 3")
        self.play(FadeIn(guide), run_time=0.5)
        self.add_sound("cloche 5")
        self.play(FadeIn(T[2, 1]), run_time=0.5)
        self.wait(1.8)

        self.next_section(r"\propriete{Chaque entier s’écrit d’\textbf{une seule} façon avec des nombres premiers.}")
        self.play(FadeOut(guide), run_time=0.3)
        self.add_sound("glisse 2 9 3")
        self.play(LaggedStart(*[FadeIn(T[x]) for x in sorted(T, key=lambda x: x[0] + x[1]) if x != (2, 1)], lag_ratio=0.12), run_time=2.4)
        self.wait(2.0)

        # Le même tableau, en aires : largeur 1/4^a, hauteur 1/9^b.
        U = 4.1 if HAUT else 4.5
        C = p(-(4 / 3) * U / 2, 1.125 * U / 2)
        ga, gb = [0.0], [0.0]
        for i in range(7):
            ga.append(ga[-1] + U / 4 ** i)
            gb.append(gb[-1] + U / 9 ** i)

        def dalle(a, b):
            g = 0.02
            x0, x1, y0, y1 = ga[a] + g, max(ga[a + 1] - g, ga[a] + 1.4 * g), gb[b] + g, max(gb[b + 1] - g, gb[b] + 1.4 * g)
            return plein([C + p(x0, -y0), C + p(x1, -y0), C + p(x1, -y1), C + p(x0, -y1)], CIEL if b == 0 else VIOLET, max(0.22, 0.62 - 0.1 * a))
        self.next_section(r"Donnons à chaque entier $n$ une aire, $\dfrac{1}{n^2}$. Plaçons d’abord $1$, $2$, $4$, $8$…")
        self.play(FadeOut(VGroup(*T.values())), FadeOut(haut), FadeOut(cote), FadeOut(regles), run_time=0.4)
        noms = {(0, 0): ("1", 46, p(0, 0)), (1, 0): (r"\dfrac14", 38, p(0, 0)), (0, 1): ("1/9", 28, p(0, 0))}

        def lu(a, b):
            t, s, d = noms[a, b]
            return nom(t, IVOIRE, C + p((ga[a] + ga[a + 1]) / 2, -(gb[b] + gb[b + 1]) / 2) + d, s)
        for a in range(5):
            self.add_sound(f"corde {2 + a}")
            self.play(FadeIn(dalle(a, 0)), *([FadeIn(lu(a, 0))] if a < 2 else []), run_time=0.45)
        self.wait(2.0)

        self.next_section("Avec $3$, d’autres rangées arrivent : $3$, $6$, $12$… Le rectangle se remplit sans trou.")
        for b in range(1, 4):
            self.add_sound(f"corde {3 + b}")
            self.play(LaggedStart(*[FadeIn(dalle(a, b)) for a in range(5)], lag_ratio=0.2), *([FadeIn(lu(0, 1))] if b == 1 else []), run_time=0.9)
        self.wait(1.4)

        bas, droite = C + p(0, -ga[0] - 1.125 * U), C + p(4 / 3 * U, 0)
        cotes = VGroup(DoubleArrow(bas - p(0, 0.22), bas + p(4 / 3 * U, -0.22), buff=0, color=CIEL, stroke_width=CONSTRUIT, tip_length=0.18), nom(r"\dfrac43", CIEL, bas + p(2 / 3 * U, -0.66), 30),
                       DoubleArrow(droite + p(0.22, 0), droite + p(0.22, -1.125 * U), buff=0, color=VIOLET, stroke_width=CONSTRUIT, tip_length=0.18), nom(r"\dfrac98", VIOLET, droite + p(0.56, -0.56 * U), 30))
        self.next_section(r"\propriete{La somme de toutes ces aires est un \textbf{produit} : largeur fois hauteur.}")
        self.add_sound("accord 3")
        self.play(FadeIn(cotes), run_time=0.7)
        self.wait(2.8)

        # Deux colonnes : la somme sur tous les entiers, le produit sur les seuls nombres premiers.
        bas, e, xs, xp, l = -2.55, 3.0, -1.7 * k, 1.7 * k, 0.72 * k
        ns, np_ = ValueTracker(1.0), ValueTracker(0.0)
        S, Q = [0.0], [1.0]
        for n in range(1, 61):
            S.append(S[-1] + 1 / n ** 2)
        for q in premiers(300):
            Q.append(Q[-1] * q * q / (q * q - 1))

        def colonne(x, h, couleur):
            return plein([p(x - l, bas), p(x - l, bas + e * h), p(x + l, bas + e * h), p(x + l, bas)], couleur, 0.5)

        def entre(T, n):
            i = min(int(n), len(T) - 2)
            return T[i] + (n - i) * (T[i + 1] - T[i])
        gauche = always_redraw(lambda: colonne(xs, entre(S, ns.get_value()), CIEL))
        droit = always_redraw(lambda: colonne(xp, entre(Q, np_.get_value()), OR))
        sol = segment(p(-3.4 * k, bas), p(3.4 * k, bas), GRIS, GUIDE)
        titres = VGroup(nom(r"1+\frac14+\frac19+\cdots", CIEL, p(xs, bas - 0.5), NOM), nom(r"\frac43\times\frac98\times\cdots", OR, p(xp, bas - 0.5), NOM))
        self.next_section("Ajoutons $5$, puis $7$, puis $11$… Tous les entiers finissent par arriver.")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        self.play(FadeIn(sol), FadeIn(titres), FadeIn(gauche), FadeIn(droit), run_time=0.5)
        self.add_sound("glisse 2 7 3")
        self.play(ns.animate.set_value(60.0), np_.animate.set_value(60.0), run_time=3.0, rate_func=rate_functions.ease_in_out_cubic)
        niveau = tirets(p(-3.2 * k, bas + e * PI ** 2 / 6), p(3.2 * k, bas + e * PI ** 2 / 6), IVOIRE)
        self.add_sound("cloche 6")
        self.play(FadeIn(niveau), run_time=0.4)
        self.wait(0.9)

        self.next_section(r"\resultat[Donc]{$1+\dfrac14+\dfrac19+\dfrac1{16}+\cdots=\dfrac43\times\dfrac98\times\dfrac{25}{24}\times\cdots$}{La somme porte sur tous les entiers. Le produit, sur les nombres premiers seuls.}")
        self.add_sound("accord 5")
        self.wait(5.0)

        self.next_section(r"\definition{Avec un exposant $s$, cette somme s’appelle la fonction \textbf{zêta} : $\zeta(s)=1+\dfrac1{2^s}+\dfrac1{3^s}+\cdots$}")
        self.wait(4.6)
