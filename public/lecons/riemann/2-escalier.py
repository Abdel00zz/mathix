#! description {Un escalier monte d'une marche à chaque nombre premier. De près, les marches sont irrégulières. La vue recule jusqu'à 1 000 : l'escalier ressemble à une courbe lisse.}
class Escalier(Scene):
    def construct(self):
        k = TOUT
        L, H = (6.4, 6.0) if HAUT else (10.4, 5.4)
        O = p(-L / 2 + 0.1, -H / 2 + 0.15)
        P = premiers(1000)
        X, x = ValueTracker(32.0), ValueTracker(0.0)   # la fin de l'axe ; là où l'on est arrivé

        def haut(t):
            """La hauteur montrée suit la largeur : 12 marches au début, 176 à la fin."""
            return 12.2 * (t / 32.0) ** 0.775

        def q(a, b):
            return O + p(a / X.get_value() * L, b / haut(X.get_value()) * H)

        def marches():
            return fil([q(a, b) for a, b in escalier(P, min(x.get_value(), X.get_value()))], OR, TRAIT)
        cadre = axes(O, L + 0.5, H + 0.35)
        S = always_redraw(marches)
        reperes = VGroup(*[VGroup(segment(q(n, 0) - p(0, 0.09), q(n, 0) + p(0, 0.09), OR, CONSTRUIT), nom(str(n), OR, q(n, 0) - p(0, 0.36), PETIT)) for n in P if n < 32])

        self.next_section("Avançons sur les entiers. À chaque nombre premier, on monte d’une marche.")
        self.play(FadeIn(cadre), run_time=0.5)
        self.add(S)
        depart = 0.0
        for i, n in enumerate(P[:11]):
            self.play(x.animate.set_value(float(n)), run_time=0.09 * (n - depart) + 0.12, rate_func=linear)
            self.add_sound(f"cloche {1 + i}")
            self.play(FadeIn(reperes[i]), run_time=0.16)
            depart = n
        self.play(x.animate.set_value(32.0), run_time=0.3, rate_func=linear)
        self.wait(0.7)

        self.next_section(r"\definition{$\pi(x)$ est le \textbf{nombre} de nombres premiers jusqu’à $x$. Ici, $\pi(10)=4$.}")
        lu = VGroup(tirets(q(10, 0), q(10, 4), IVOIRE), tirets(q(10, 4), q(0, 4), IVOIRE), point(q(10, 4), IVOIRE), nom("4", IVOIRE, q(0, 4) - p(0.3, 0), NOM), nom("10", IVOIRE, q(10, 0) - p(0, 0.72), NOM))
        self.add_sound("accord 3")
        self.play(FadeIn(lu), run_time=0.7)
        self.wait(4.4)

        self.next_section(r"\attention{Ici, $\pi$ n’est pas le nombre $3{,}14$. C’est le nom d’une fonction.}")
        self.wait(3.4)

        self.next_section("De près, aucun rythme. Après $11$ vient $13$. Après $23$, il faut attendre $29$.")
        court, long = [fil([q(a, h), q(b, h)], CORAIL, FORT + 1) for a, b, h in ((11, 13, 5), (23, 29, 9))]
        self.play(FadeOut(lu), run_time=0.3)
        self.wait(1.2)
        self.add_sound("goutte 6")
        self.play(Create(court), run_time=0.4)
        self.wait(1.2)
        self.add_sound("goutte 2")
        self.play(Create(long), run_time=0.9)
        self.wait(1.8)

        self.next_section(r"Reculons jusqu’à $1\,000$. Les $168$ marches forment une courbe presque lisse.")
        self.play(FadeOut(court), FadeOut(long), FadeOut(reperes), run_time=0.4)
        x.set_value(1000.0)
        self.add_sound("glisse 2 8 4")
        self.play(X.animate.set_value(1000.0), run_time=4.6, rate_func=rate_functions.ease_in_out_cubic)
        fin = VGroup(nom(r"1\,000", OR, O + p(L, -0.38), PETIT), nom("168", OR, O + p(-0.45, 168 / haut(1000.0) * H), PETIT))
        self.play(FadeIn(fin), run_time=0.4)
        self.wait(1.6)
        self.next_section("D’où vient cet ordre ?")
        self.add_sound("corde 2")
        self.wait(2.6)
