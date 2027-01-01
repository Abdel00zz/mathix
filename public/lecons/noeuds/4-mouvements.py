#! description {Trois mouvements d'un dessin de nœud : défaire une boucle, séparer deux brins, glisser un brin sur un croisement. Puis un trèfle dont on change un croisement se déroule en un simple anneau.}
class Mouvements(Scene):
    def construct(self):
        D = ou(4.15, 2.6)
        k = ou(1.0, 0.62)
        e = ou(TRAIT, 7.5)
        H = 0.24 * ou(1, 0.75)
        S = np.linspace(-2.6, 2.6, 121)
        T = np.linspace(-1, 1, 81)
        un, deux, trois = ValueTracker(1), ValueTracker(1), ValueTracker(1)

        def ligne(x, y, z, cx):
            return np.stack([k * x + cx, k * y + 0.35, z], axis=1)

        def boucle():
            c = 1.45 * un.get_value() - 0.35
            v = 0.12 + 0.88 * un.get_value()
            x = 0.78 * S * (S * S - c) / (S * S + 0.8)
            y = 2.5 * v / (1 + 0.75 * S * S) - 1.0 * v
            return dessin([(ligne(x, y, np.tanh(1.5 * S), -D), CORDE, False)], h=H, e=e)

        def paire():
            b = 1.25 * deux.get_value() * np.exp(-3.4 * T * T)
            return dessin([(ligne(-0.62 + b, 1.55 * T, 0 * T, 0), CORDE, False), (ligne(0.62 - b, 1.55 * T, 0 * T + 1, 0), OR, False)], h=H, e=e)

        def triple():
            y = 0.74 * trois.get_value() * (1 - T ** 4)
            return dessin([(ligne(1.45 * T, 1.25 * T, 0 * T, D), CORDE, False), (ligne(1.45 * T, -1.25 * T, 0 * T + 0.8, D), CORDE, False),
                           (ligne(1.75 * T, y, 0 * T + 1.6, D), OR, False)], h=H, e=e)

        self.next_section("Quand la corde bouge, son dessin change. Trois mouvements suffisent.")
        g = [always_redraw(f) for f in (boucle, paire, triple)]
        n = [lettre(str(i + 1), 40, IVOIRE, p(D * (i - 1), ou(-2.35, -1.7))) for i in range(3)]
        for i in range(3):
            self.add_sound(f"goutte {i + 2}")
            self.play(FadeIn(g[i], n[i]), run_time=0.7)
        self.wait(1.2)

        self.next_section("Le premier défait une boucle. Il enlève un croisement.")
        self.add_sound("glisse 5 2 2")
        self.play(un.animate.set_value(0), run_time=2.0, rate_func=DOUX)
        self.wait(1.5)

        self.next_section("Le deuxième sépare deux brins posés l’un sur l’autre. Il en enlève deux.")
        self.add_sound("glisse 5 2 2")
        self.play(deux.animate.set_value(0), run_time=2.0, rate_func=DOUX)
        self.wait(1.7)

        self.next_section("Le troisième glisse un brin par-dessus un croisement. Leur nombre ne change pas.")
        self.add_sound("glisse 3 5 3")
        self.play(trois.animate.set_value(-1), run_time=2.6, rate_func=DOUX)
        self.wait(1.7)

        self.next_section(r"\propriete{Deux dessins montrent le même nœud exactement quand ces \textbf{trois mouvements} mènent de l’un à l’autre.}")
        self.add_sound("accord 3")
        self.play(un.animate.set_value(1), deux.animate.set_value(1), trois.animate.set_value(1), run_time=2.4, rate_func=DOUX)
        self.wait(2.2)

        self.next_section("Changeons un croisement du trèfle : le brin de dessous passe dessus.")
        K = ou(1.0, 0.86)
        t = np.linspace(0, TAU, 281)[:-1]
        c = ValueTracker(0)
        r = ValueTracker(0)
        u = ((t - 1.35) % TAU) / TAU
        q = np.clip((u - 0.9) / 0.1, 0, 1)
        bas = np.where(u < 0.9, 1 - 2 * u / 0.9, -1 + 2 * q * q * (3 - 2 * q))

        def noeud():
            a, b = c.get_value(), r.get_value()
            x = (1 + 1.1 * b) * np.sin(t) + 2 * (1 - b) * np.sin(2 * t)
            y = (1 + 1.1 * b) * np.cos(t) - 2 * (1 - b) * np.cos(2 * t)
            return dessin([(np.stack([K * x, K * y, 1.4 * ((1 - a) * -np.sin(3 * t) + a * bas)], axis=1), CORDE, True)], h=0.24)
        self.play(FadeOut(*g, *n), run_time=0.4)
        m = always_redraw(noeud)
        self.play(FadeIn(m), run_time=0.6)
        o = anneau_autour(p(-1.3 * K, -0.75 * K), 0.42)
        self.play(Create(o), run_time=0.5)
        self.wait(0.4)
        self.add_sound("corde 3")
        self.play(c.animate.set_value(1), run_time=1.0, rate_func=DOUX)
        self.wait(0.6)
        self.play(FadeOut(o), run_time=0.4)

        self.next_section(r"\attention{Tout le nœud se défait ! Un seul croisement peut \textbf{tout changer}.}")
        self.add_sound("glisse 6 2 4")
        self.play(r.animate.set_value(1), run_time=4.2, rate_func=DOUX)
        self.add_sound("grave")
        self.wait(1.4)
