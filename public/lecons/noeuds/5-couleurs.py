#! description {Les trois brins du trèfle prennent trois couleurs : à chaque croisement, on voit les trois. Quand un brin glisse sous un autre, sa partie cachée prend la troisième couleur. L'anneau n'a qu'une couleur.}
class Couleurs(Scene):
    def construct(self):
        K = ou(0.98, 0.84)
        P = points(trefle, k=K)
        b = brins(P)
        g = VGroup(*b)
        self.next_section("Un brin va d’une coupure à la suivante. Le trèfle a trois brins.")
        self.add(g)
        self.wait(0.9)
        for i, c in enumerate((CIEL, OR, CORAIL)):
            self.add_sound(f"cloche {i + 2}")
            self.play(b[i].animate.set_stroke(c, TRAIT), run_time=0.6)
        self.wait(1.0)

        self.next_section(r"\definition{Un dessin est \textbf{tricolorable} si chaque croisement montre une ou trois couleurs, et s’il utilise plus d’une couleur.}")
        self.add_sound("accord 1")
        self.wait(4.8)

        self.next_section("Vérifions le trèfle. Chaque croisement montre bien les trois couleurs.")
        l = [anneau_autour(p(x * K, y * K), 0.46, IVOIRE) for x, y in ((0, 1.5), (1.3, -0.75), (-1.3, -0.75))]
        for i, a in enumerate(l):
            self.add_sound(f"cloche {i + 3}")
            self.play(Create(a), run_time=0.6)
            self.wait(0.35)
        self.wait(0.9)

        self.next_section("Glissons un brin sous un autre. Sa partie cachée prend la troisième couleur.")
        d = ou(2.7, 0)
        v = ou(0, 2.05)
        k = ou(0.86, 0.66)
        s = ValueTracker(0.0)
        T = np.linspace(-1, 1, 121)
        cx, cy = ou(3.2, 0), ou(0, -2.0)
        a = ou(1.35, 0.95)

        def paire():
            x = 1.45 * s.get_value() * np.exp(-3.6 * T * T)
            A = np.stack([cx - a * (0.62 - x), cy + a * 1.7 * T, 0 * T], axis=1)
            B = np.stack([cx + a * (0.62 - x), cy + a * 1.7 * T, 0 * T + 1], axis=1)
            m = morceaux(A, dessus(A, B[::2], 0.24), False)
            c = [CIEL, CORAIL, CIEL] if len(m) == 3 else [CIEL, CIEL]
            return VGroup(trait(B, OR), *[trait(q, c[i]) for i, q in enumerate(m)])
        self.play(FadeOut(*l), g.animate.scale(k).shift(p(-d, v)), run_time=0.9, rate_func=DOUX)
        m = always_redraw(paire)
        self.play(FadeIn(m), run_time=0.5)
        self.add_sound("glisse 2 5 2")
        self.play(s.animate.set_value(1), run_time=2.0, rate_func=DOUX)
        self.wait(1.5)

        self.next_section(r"\propriete{Les trois mouvements \textbf{conservent} cette qualité.}")
        self.add_sound("accord 3")
        self.play(s.animate.set_value(0), run_time=1.6, rate_func=DOUX)
        self.play(s.animate.set_value(1), run_time=1.6, rate_func=DOUX)
        self.wait(0.8)

        self.next_section("L’anneau n’a qu’un brin, donc une seule couleur. Il n’est pas tricolorable.")
        o = Circle(radius=ou(1.5, 1.2), color=CIEL, stroke_width=TRAIT).move_to(p(cx, cy)).couche("courbe")
        self.play(FadeOut(m), run_time=0.4)
        self.add_sound("goutte 3")
        self.play(Create(o), run_time=1.0)
        self.wait(2.6)

        self.next_section(r"\propriete{Aucun mouvement ne mène du trèfle à l’anneau : le trèfle est \textbf{noué}.}")
        self.add_sound("accord 5")
        self.wait(3.8)
