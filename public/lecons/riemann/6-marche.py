#! description {À gauche, un point monte sur la droite critique. À droite, sa valeur par zêta dessine des boucles et traverse l'origine à chaque zéro. Sur une droite voisine, les boucles manquent l'origine.}
class Marche(Scene):
    def construct(self):
        if HAUT:
            G, O, U, e = p(-3.0, -2.75), p(0.6, 0), 1.2, 0.222
        else:
            G, O, U, e = p(-4.7, -2.72), p(1.25, 0.05), 1.95, 0.226
        FIN = 26.0
        N = 520
        T = [FIN * i / N for i in range(N + 1)]

        def image(a):
            """Les valeurs de zêta le long de la droite verticale de partie réelle a."""
            V = [zeta(complex(a, t)) for t in T]
            return [O + U * p(s.real, s.imag) for s in V]
        L = image(0.5)
        t = ValueTracker(0.0)

        def valeur():
            s = zeta(complex(0.5, t.get_value()))
            return O + U * p(s.real, s.imag)

        def gauche(h):
            return G + p(0, e * h)
        bande = plein([gauche(0) - p(0.8, 0), gauche(FIN) - p(0.8, 0), gauche(FIN) + p(0.8, 0), gauche(0) + p(0.8, 0)], GRIS, 0.13)
        ligne = segment(gauche(0), gauche(FIN), VIOLET, FORT, 0.55)
        bornes = VGroup(*[nom(x, GRIS, gauche(0) + p(d, -0.4), PETIT) for x, d in (("0", -0.8), (r"\frac12", 0), ("1", 0.8))])
        plan = VGroup(fleche(O - p(1.75 * U, 0), O + p(2.6 * U, 0), GRIS, GUIDE + 0.6, 0.2), fleche(O - p(0, 1.45 * U), O + p(0, 1.55 * U), GRIS, GUIDE + 0.6, 0.2), nom("0", GRIS, O + p(-0.24, -0.27), PETIT))

        self.next_section(r"\definition{La \textbf{droite critique} est l’ensemble des points $s=\dfrac12+it$, où $t$ est réel.}")
        self.add_sound("corde 3")
        self.play(FadeIn(bande), FadeIn(bornes), run_time=0.5)
        self.play(Create(ligne), run_time=1.2)
        self.wait(2.8)

        ici = always_redraw(lambda: point(gauche(t.get_value()), IVOIRE, 0.11))

        def chemin():
            i = int(t.get_value() / FIN * N)
            return fil(L[:i + 1] + [valeur()], CIEL, TRAIT)
        trace = always_redraw(chemin)
        la = always_redraw(lambda: point(valeur(), IVOIRE, 0.11))
        self.next_section(r"À gauche, $s$ monte sur cette droite. À droite, voici sa valeur $\zeta(s)$.")
        self.play(FadeIn(plan), FadeIn(ici), FadeIn(la), run_time=0.5)
        self.add(trace)
        self.bring_to_front(la)
        self.add_sound("glisse 2 5 4")
        self.play(t.animate.set_value(11.5), run_time=4.4, rate_func=DOUX)
        self.wait(0.4)

        def zero(i, d):
            """Monte jusqu'au zéro numéro i, et le marque des deux côtés."""
            self.play(t.animate.set_value(ZEROS[i]), run_time=d, rate_func=DOUX)
            self.add_sound(f"cloche {3 + 2 * i}")
            self.play(FadeIn(point(gauche(ZEROS[i]), CORAIL, 0.12)), FadeIn(nom(str(round(ZEROS[i], 2)).replace(".", "{,}"), CORAIL, gauche(ZEROS[i]) + p(1.35, 0), PETIT)), Flash(O, color=CORAIL, line_length=0.3, flash_radius=0.25), run_time=0.6)
        self.next_section(r"À la hauteur $14{,}13$, la courbe passe exactement par $0$. Voici le premier zéro.")
        zero(0, 1.5)
        self.wait(2.0)
        self.next_section("Les deux suivants sont à $21{,}02$ et à $25{,}01$.")
        zero(1, 2.0)
        zero(2, 1.3)
        self.play(t.animate.set_value(26.0), run_time=0.4, rate_func=DOUX)
        self.wait(0.8)

        self.next_section(r"Décalons un peu la droite. Les boucles ne passent plus par $0$.")
        M = image(0.8)
        fixe, autre, debut = fil(L[30:], CIEL, TRAIT), fil(M[30:], CIEL, TRAIT), fil(L[:31], CIEL, TRAIT)
        self.remove(trace)
        self.add(debut, fixe)
        self.play(FadeOut(ici), FadeOut(la), FadeOut(debut), run_time=0.4)
        self.add_sound("glisse 5 3 2")
        self.play(Transform(fixe, autre), ligne.animate.shift(p(0.48, 0)), run_time=2.0, rate_func=DOUX)
        self.wait(1.8)

        r = min(np.linalg.norm(q - O) for q in M[30:])
        self.next_section(r"\attention{Passer \textbf{près} de $0$ ne suffit pas. Un zéro demande exactement $\zeta(s)=0$.}")
        self.add_sound("goutte 2")
        self.play(FadeIn(plein([polaire(r, TAU * i / 60, O) for i in range(60)], CORAIL, 0.35)), FadeIn(Circle(radius=r, color=CORAIL, stroke_width=CONSTRUIT).move_to(O)), FadeIn(point(O, CORAIL, 0.07)), plan[2].animate.shift(p(-0.26, -0.2)), run_time=0.7)
        self.wait(3.6)
