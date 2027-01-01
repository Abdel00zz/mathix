#! description {Une région ronde est entourée de voisines. Avec six voisines, deux couleurs alternent autour et trois couleurs suffisent. Avec cinq, l'alternance se bloque : il faut une quatrième couleur.}
class Couronnes(Scene):
    def construct(self):
        B, O, C, V = TEINTES
        r = (1.0 * ou(1, 0.95), 2.35 * ou(1, 0.95))

        def tour(n, L, dernier=True):
            g = couronne(n, [VIDE] * n, B, r)
            h = couronne(n, L, B, r)
            self.play(FadeIn(g), run_time=0.5)
            for i in range(n):
                self.add_sound(f"goutte {2 + TEINTES.index(L[i])}")
                if i == n - 1 and not dernier:
                    self.add_sound("grave")
                self.play(FadeIn(h[i]), run_time=0.36)
            return h
        self.next_section("Ces quatre régions se touchent toutes. Il faut donc quatre couleurs.")
        tour(3, [O, C, V])
        self.wait(3.2)

        self.next_section("Plaçons six voisines autour d’une région. Deux couleurs alternent : trois suffisent en tout.")
        self.clear()
        tour(6, [O, C, O, C, O, C])
        self.wait(3.0)

        self.next_section("Avec cinq voisines, l’alternance se bloque : la dernière touche le jaune et le corail.")
        self.clear()
        g = couronne(5, [O, C, O, C, VIDE], B, r)
        self.play(FadeIn(couronne(5, [VIDE] * 5, B, r)), run_time=0.5)
        for i in range(4):
            self.add_sound(f"goutte {3 + i % 2}")
            self.play(FadeIn(g[i]), run_time=0.36)
        self.wait(1.6)
        self.add_sound("cloche 5")
        self.play(FadeIn(couronne(5, [O, C, O, C, V], B, r)[4]), run_time=0.6)
        self.wait(1.0)

        self.next_section(r"\propriete{Un nombre \textbf{impair} de voisines en couronne demande quatre couleurs.}")
        self.clear()
        z = ou(1.0, 0.72)
        L = [(3, [O, C, V]), (5, [O, C, O, C, V]), (7, [O, C, O, C, O, C, V])]
        t = VGroup(*[couronne(n, c, B, (0.62 * z, 1.45 * z), p(3.35 * z * (i - 1), 0)) for i, (n, c) in enumerate(L)])
        self.add_sound("accord 3")
        self.play(FadeIn(t, lag_ratio=0.2), run_time=1.2)
        self.wait(4.0)

        self.next_section(r"\attention{Cinq voisines ne demandent \textbf{pas} cinq couleurs.}")
        self.add_sound("grave")
        self.play(t[0].animate.set_opacity(0.2), t[2].animate.set_opacity(0.2), run_time=0.7)
        self.wait(3.8)
