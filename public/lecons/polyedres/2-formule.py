#! description {Un cube, un tétraèdre, une pyramide et un dodécaèdre passent l'un après l'autre. On compte sommets moins arêtes plus faces : on trouve deux à chaque fois. Un solide convexe garde en lui tous les segments qui joignent deux de ses points.}
class Formule(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=66 * DEGREES, theta=-62 * DEGREES, zoom=1.25 * TOUT)

        def montre(s, r=0.1):
            P, F = s
            return VGroup(dessin(P, F, clair=0.5), VGroup(*[perle(q, OR, r) for q in P]))

        def tourne(g, t, a=-0.24):
            self.play(Rotate(g, a, axis=OUT, about_point=ORIGIN), run_time=t, rate_func=DOUX)
        g = montre(cube(1.95))
        self.next_section("Prenons les sommets, enlevons les arêtes, ajoutons les faces.")
        self.play(FadeIn(g), run_time=0.7)
        tourne(g, 2.6)

        self.next_section(r"\ligne[Cube]{8-12+6=2}{Pour le cube, on trouve deux.}")
        self.add_sound("goutte 2")
        tourne(g, 2.4)
        suite = [
            (r"\ligne[Tétraèdre]{4-6+4=2}{Pour le tétraèdre, deux encore.}", tetraedre(2.1), "goutte 3"),
            (r"\ligne[Pyramide]{5-8+5=2}{Une pyramide à base carrée : toujours deux.}", pyramide(1.5), "goutte 4"),
            (r"\resultat[Dodécaèdre]{20-30+12=2}{}", dodecaedre(1.85), "accord 2"),
        ]
        for texte, s, son in suite:
            self.next_section(texte)
            h = montre(s, 0.09)
            self.add_sound(son)
            self.play(FadeOut(g), FadeIn(h), run_time=0.5)
            g = h
            tourne(g, 2.6, -0.42)

        self.next_section(r"\definition{Un polyèdre est \textbf{convexe} quand tout segment entre deux de ses points reste dedans.}")
        a, b = p(-0.75, -0.8, 0.95), p(0.9, 0.75, -0.85)
        s = Line(a, b, color=CORAIL, stroke_width=9)
        self.play(FadeOut(g[1]), FadeIn(perle(a, CORAIL, 0.11), perle(b, CORAIL, 0.11)), run_time=0.4)
        self.add_sound("cloche 3")
        self.play(Create(s), run_time=0.9)
        self.move_camera(theta=-36 * DEGREES, run_time=2.6, rate_func=DOUX)
        self.wait(0.9)

        self.next_section("Celui-ci a un creux : il n’est pas convexe.")
        self.clear()
        self.set_camera_orientation(phi=52 * DEGREES, theta=12 * DEGREES, zoom=1.2 * TOUT)
        h = 0.8
        E = [(-1.5, -1.5), (1.5, -1.5), (1.5, -0.3), (-0.3, -0.3), (-0.3, 1.5), (-1.5, 1.5)]
        P = [p(x, y, z) for z in (-h, h) for x, y in E]
        F = [[0, 1, 2, 3], [0, 3, 4, 5], [6, 7, 8, 9], [6, 9, 10, 11]] + [[i, (i + 1) % 6, 6 + (i + 1) % 6, 6 + i] for i in range(6)]
        faces = VGroup(*[facette([P[i] for i in f], FACE, 0.5) for f in F])
        traits = VGroup(*[Line(1.008 * P[i], 1.008 * P[j], color=IVOIRE, stroke_width=4) for i, j in aretes(F) if (i, j) not in ((0, 3), (6, 9))])
        a, b = p(1.2, -0.7, 0.3), p(-0.75, 1.2, 0.3)
        self.play(FadeIn(faces, traits), run_time=0.5)
        self.add_sound("grave")
        self.play(FadeIn(perle(a, CORAIL, 0.11), perle(b, CORAIL, 0.11)), Create(Line(a, b, color=CORAIL, stroke_width=9)), run_time=0.8)
        self.move_camera(theta=36 * DEGREES, run_time=2.2, rate_func=DOUX)

        self.next_section(r"\propriete{Formule d’Euler. Pour tout polyèdre convexe : \textbf{$S-A+F=2$}.}")
        self.clear()
        self.set_camera_orientation(phi=66 * DEGREES, theta=-62 * DEGREES, zoom=1.25 * TOUT)
        g = montre(icosaedre(1.9), 0.09)
        self.add_sound("accord 5")
        self.play(FadeIn(g), run_time=0.6)
        tourne(g, 4.2, -0.9)
