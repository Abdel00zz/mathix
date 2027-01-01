#! description {L'ombre d'un trèfle est une courbe plate. On coupe le trait du brin de dessous : c'est un diagramme. Une boucle et deux boucles se déplient. Trois nœuds sont rangés selon leurs croisements : trois, quatre, cinq.}
#! point M dans -2.3:2.3 -2.5:2.8
class Dessin(ThreeDScene):
    def construct(self):
        K = 0.98
        self.set_camera_orientation(phi=64 * DEGREES, theta=-78 * DEGREES, zoom=0.98 * TOUT)

        self.next_section("Éclairons le trèfle par le haut. Son ombre est une courbe plate.")
        P = points(trefle, k=K)
        haut = tube(lambda u: K * trefle(u) + p(0, 0, 1.7), 0.24, contour=0)
        sol = trait(P, "#38619F", 15).shift(p(0, 0, -1.3))
        self.add(haut)
        self.wait(0.6)
        self.add_sound("souffle 2")
        self.play(Create(sol), run_time=1.6, rate_func=DOUX)
        self.wait(0.7)
        self.add_sound("glisse 3 6 2")
        self.move_camera(phi=0, theta=-90 * DEGREES, zoom=0.94 * TOUT, added_anims=[sol.animate.shift(p(0, 0, 1.3))], run_time=2.2, rate_func=DOUX)
        self.play(FadeOut(haut), sol.animate.set_stroke("#4FB4E8", TRAIT), run_time=0.7)

        self.next_section("L’ombre ne dit pas quel brin passe dessus. Coupons le trait de dessous.")
        h = ValueTracker(0.0)
        g = always_redraw(lambda: dessin([(P, CORDE, True)], h=h.get_value()))
        self.remove(sol)
        self.add(g)
        self.wait(1.6)
        self.add_sound("goutte 3")
        self.play(h.animate.set_value(0.24), run_time=1.0, rate_func=DOUX)
        self.wait(1.3)

        self.next_section(r"\definition{Ce dessin est un \textbf{diagramme}. Deux brins s’y superposent en un \textbf{croisement}.}")
        l = VGroup(*[anneau_autour(q, 0.4) for q, i, j in croisements(P)])
        for i, a in enumerate(l):
            self.add_sound(f"cloche {i + 2}")
            self.play(Create(a), run_time=0.5)
        self.wait(3.0)
        self.wait(0.8)
        self.play(FadeOut(l, g), run_time=0.5)
        self.set_camera_orientation(zoom=1.0)

        self.next_section("Un croisement, deux croisements : ces boucles se déplient toutes seules.")
        d = ou(2.7, 1.75)
        a = ou(1.45, 1.05)
        b = ValueTracker(1.0)

        def une(t):
            c = 0.95 * b.get_value()
            return a * np.array([np.cos(t) + c * np.cos(2 * t), np.sin(t) + c * np.sin(2 * t), np.sin(t) / a])

        def deux(t):
            c = 0.62 * b.get_value()
            return a * np.array([np.cos(t) + c * np.cos(3 * t), np.sin(t) + c * np.sin(3 * t), np.cos(t) / a])
        m = always_redraw(lambda: dessin([(points(une, 200) - p(d + 0.6 * b.get_value(), 0), CORDE, True), (points(deux, 240) + p(d, 0), CORDE, True)], h=0.2))
        self.play(FadeIn(m), run_time=0.6)
        self.wait(1.1)
        self.add_sound("glisse 5 2 2")
        self.play(b.animate.set_value(0), run_time=2.6, rate_func=DOUX)
        self.wait(0.6)

        self.next_section(r"\propriete{Un nœud qui ne se défait pas a au moins \textbf{trois} croisements.}")
        self.add_sound("accord 3")
        e = ou(4.2, 2.6)
        k = ou(1.0, 0.62)
        N = [(points(trefle, k=0.56 * k), 3), (points(huit, k=1.62 * k), 4), (points(cinq, k=0.62 * k), 5)]
        N = [(P + p(e * (i - 1), 0.35), n) for i, (P, n) in enumerate(N)]
        l = [dessin([(P, CORDE, True)], h=0.19 * ou(1, 0.8), e=ou(TRAIT, 7)) for P, n in N]
        c = [lettre(str(n), 40, IVOIRE, p(e * (i - 1), ou(-2.35, -1.6))) for i, (P, n) in enumerate(N)]
        n = dessin([(points(trefle, k=0.98 * k) + p(0, 0.35), CORDE, True)], h=0.24 * ou(1, 0.8), e=ou(TRAIT, 7))
        self.play(FadeOut(m), FadeIn(n), run_time=0.8)
        self.wait(3.2)

        self.next_section("Rangeons les nœuds selon ce nombre. Voici le nœud de huit, puis un nœud à cinq croisements.")
        self.play(ReplacementTransform(n, l[0]), FadeIn(c[0]), run_time=0.9, rate_func=DOUX)
        self.add_sound("cloche 3")
        self.play(FadeIn(l[1], c[1]), run_time=0.7)
        self.wait(0.6)
        self.add_sound("cloche 5")
        self.play(FadeIn(l[2], c[2]), run_time=0.7)
        self.wait(1.5)

        self.next_section("Suivons le brin doré : il part d’une coupure, passe une fois dessus, et finit à une autre.")
        q = 2.55
        b = brins(points(huit, k=q), h=0.24)
        self.play(FadeOut(*l, *c), run_time=0.5)
        self.play(FadeIn(*b), run_time=0.6)
        self.add_sound("corde 4")
        self.play(b[3].animate.set_stroke(OR, TRAIT), run_time=1.0)
        self.wait(2.6)
        M = etoile(p(0, 0.05), IVOIRE, 0.14)
        self.play(GrowFromCenter(M), run_time=0.4)
