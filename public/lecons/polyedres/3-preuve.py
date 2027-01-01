#! description {On enlève la face du dessus d'un cube et on l'aplatit. On efface ensuite les arêtes une à une, du bord vers le centre. Le compte sommets moins arêtes plus faces reste égal à un, jusqu'au dernier point.}
class Preuve(ThreeDScene):
    def construct(self):
        P, F = cube(1.95)
        G, r = 2.35, 0.95
        k = np.linalg.norm(P[0]) / np.sqrt(3)
        B = [(r if q[2] < 0 else G) * p(np.sign(q[0]), np.sign(q[1])) for q in P]
        F = [f for f in F if sum([P[i][2] for i in f]) < 1]  # sans la face du dessus
        haut = facette([1.0 * P[i] for i in (4, 5, 6, 7)], FACE, 0.62)
        t = ValueTracker(0.0)

        def ici(i):
            x = t.get_value()
            return P[i] * (1 - x) + B[i] * x
        E = [(4, 5), (5, 6), (6, 7), (4, 7), (0, 4), (1, 5), (2, 6), (3, 7), (0, 1), (1, 2), (2, 3), (0, 3)]

        def monte():
            return VGroup(*[facette([ici(i) for i in f], FACE, 0.62) for f in F], *[Line(ici(a), ici(b), color=IVOIRE, stroke_width=5) for a, b in E], *[perle(ici(i), OR, 0.1) for i in range(8)])
        self.set_camera_orientation(phi=58 * DEGREES, theta=-66 * DEGREES, zoom=1.15 * TOUT)
        g = always_redraw(monte)
        self.next_section("Enlevons la face du dessus d’un cube. Étirons son bord, puis aplatissons le tout.")
        self.add(g)
        self.add(haut)
        self.wait(0.6)
        self.add_sound("souffle 3")
        self.play(haut.animate.shift(p(0, 0, 1.5)), run_time=1.1, rate_func=DOUX)
        self.play(FadeOut(haut), run_time=0.35)
        self.add_sound("glisse 6 2 4")
        self.move_camera(phi=0, theta=-90 * DEGREES, zoom=1.02 * TOUT, added_anims=[t.animate.set_value(1.0)], run_time=3.2, rate_func=DOUX)

        # la figure à plat : chaque morceau s'efface à son tour
        self.remove(g)
        d = 0.03
        faces = {}
        for f in F:
            faces[tuple(sorted(f))] = facette([B[i] for i in f], FACE, 0.62)
        traits = {e: Line(B[e[0]] + p(0, 0, d), B[e[1]] + p(0, 0, d), color=IVOIRE, stroke_width=5) for e in E}
        points = [perle(B[i], OR, 0.1) for i in range(8)]
        self.add(*faces.values(), *traits.values(), *points)

        y = -3.05
        n = [8, 12, 5]

        def compte():
            s = VGroup()
            for x, v, c in ((-1.5, str(n[0]), OR), (-0.95, "-", IVOIRE), (-0.4, str(n[1]), IVOIRE), (0.15, "+", IVOIRE), (0.65, str(n[2]), "#8CCBF5"), (1.15, "=", IVOIRE), (1.6, "1", CORAIL)):
                s.add(lettre(v, 44, c, p(x, y)))
            return s
        total = compte()
        self.next_section("Il manque une face. Il faut donc montrer que ce dessin donne $1$.")
        self.play(FadeIn(total), run_time=0.5)
        self.add_sound("cloche 3")
        self.wait(2.9)

        def efface(quoi, ds, da, df, son, duree=0.55, pause=0.12):
            nonlocal total
            n[0] -= ds
            n[1] -= da
            n[2] -= df
            self.remove(total)
            total = compte()
            self.add(total)
            self.add_sound(son)
            self.play(*[FadeOut(x) for x in quoi], run_time=duree)
            self.wait(pause)
        A = traits
        self.next_section("Effaçons une arête du bord. Une face part avec elle : le total ne change pas.")
        self.play(A[(4, 5)].animate.set_color(CORAIL), run_time=0.4)
        efface([A[(4, 5)], faces[(0, 1, 4, 5)]], 0, 1, 1, "goutte 5", 0.8, 0.9)
        for e, f, s in (((5, 6), (1, 2, 5, 6), 4), ((6, 7), (2, 3, 6, 7), 3), ((4, 7), (0, 3, 4, 7), 2)):
            efface([A[e], faces[f]], 0, 1, 1, f"goutte {s}", 0.5)

        self.next_section("Effaçons une arête qui pend. Un sommet part avec elle : le total ne change pas.")
        self.play(A[(0, 4)].animate.set_color(CORAIL), run_time=0.4)
        efface([A[(0, 4)], points[4]], 1, 1, 0, "cloche 5", 0.8, 0.9)
        for a, b, s in ((1, 5, 4), (2, 6, 3), (3, 7, 2)):
            efface([A[(a, b)], points[b]], 1, 1, 0, f"cloche {s}", 0.5)

        self.next_section("Continuons. À la fin, il reste un seul point : le total vaut bien $1$.")
        efface([A[(0, 1)], faces[(0, 1, 2, 3)]], 0, 1, 1, "goutte 4", 0.6)
        for e, i, s in (((1, 2), 1, 4), ((2, 3), 2, 3), ((0, 3), 3, 2)):
            efface([A[e], points[i]], 1, 1, 0, f"cloche {s}", 0.55)
        self.play(points[0].animate.scale(1.5), run_time=0.5)
        self.wait(1.6)

        self.next_section(r"\propriete{On remet la face enlevée : \textbf{$S-A+F=1+1=2$}.}")
        self.clear()
        self.set_camera_orientation(phi=66 * DEGREES, theta=-62 * DEGREES, zoom=1.15 * TOUT)
        P, F = cube(1.95)
        c = VGroup(dessin(P, F, clair=0.62), VGroup(*[perle(q, OR, 0.1) for q in P]))
        self.add_sound("accord 5")
        self.play(FadeIn(c), run_time=0.5)
        self.play(Rotate(c, -0.5, axis=OUT, about_point=ORIGIN), run_time=3.6, rate_func=DOUX)
