#! description {Une pyramide, un cube et un dodécaèdre tournent ensemble : toutes leurs faces sont planes. Sur le cube, on allume une face, une arête et un sommet. Un cylindre, dont le côté est courbe, n'est pas un polyèdre.}
class Polyedre(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=66 * DEGREES, theta=-64 * DEGREES, zoom=ou(1.12, 0.8))
        e = 3.3
        L = [(pyramide(1.15), -e), (cube(1.65), 0), (dodecaedre(1.5), e)]
        g = VGroup(*[dessin(P, F, c=p(x * np.cos(26 * DEGREES), x * np.sin(26 * DEGREES))) for (P, F), x in L])
        self.next_section("Une pyramide, un cube, un solide à douze faces. Toutes leurs faces sont planes.")
        self.play(FadeIn(g, lag_ratio=0.2), run_time=1.0)
        self.add_sound("glisse 2 5 3")
        self.play(*[Rotate(x, 0.9, axis=OUT, about_point=p(y * np.cos(26 * DEGREES), y * np.sin(26 * DEGREES))) for x, (s, y) in zip(g, L)], run_time=3.2, rate_func=DOUX)

        self.next_section(r"\definition{Un \textbf{polyèdre} est un solide dont toutes les faces sont des polygones.}")
        self.play(*[Rotate(x, 0.9, axis=OUT, about_point=p(y * np.cos(26 * DEGREES), y * np.sin(26 * DEGREES))) for x, (s, y) in zip(g, L)], run_time=3.6, rate_func=DOUX)
        self.wait(0.6)

        P, F = cube(2.1)
        self.play(FadeOut(g), run_time=0.4)
        self.set_camera_orientation(phi=66 * DEGREES, theta=-62 * DEGREES, zoom=1.2 * TOUT)
        c = dessin(P, F, clair=0.42)
        self.next_section("Chaque face est bordée par des arêtes. Les arêtes se rejoignent aux sommets.")
        self.play(FadeIn(c), run_time=0.6)
        self.add_sound("cloche 2")
        self.play(FadeIn(facette([1.004 * P[i] for i in F[3]], "#9BD5FF", 0.9)), run_time=0.6)
        a = Line(1.02 * P[1], 1.02 * P[5], color=CORAIL, stroke_width=11)
        self.add_sound("cloche 3")
        self.play(Create(a), run_time=0.7)
        s = perle(P[5], OR, 0.14)
        self.add_sound("cloche 4")
        self.play(FadeIn(s), run_time=0.5)
        self.wait(1.4)

        self.next_section("On note $S$ le nombre de sommets, $A$ celui des arêtes, $F$ celui des faces.")
        self.add_sound("accord 2")
        self.play(*[FadeIn(perle(q, OR, 0.1)) for q in P], FadeOut(s), run_time=0.8)
        self.move_camera(theta=-28 * DEGREES, run_time=3.0, rate_func=DOUX)
        self.wait(0.6)

        self.next_section(r"\attention{Un cylindre n’est \textbf{pas} un polyèdre : sa paroi est courbe.}")
        self.clear()
        self.set_camera_orientation(phi=66 * DEGREES, theta=-62 * DEGREES, zoom=1.2 * TOUT)
        r, h = 1.15, 1.25
        cy = VGroup(
            Surface(lambda u, v: p(r * np.cos(u), r * np.sin(u), v), u_range=[0, TAU], v_range=[-h, h], lisse=True, resolution=(64, 1), fill_color=FACE, stroke_opacity=0, contour=0),
            Surface(lambda u, v: p(r * v * np.cos(u), r * v * np.sin(u), h), u_range=[0, TAU], v_range=[0, 1], lisse=True, resolution=(64, 1), fill_color=FACE, stroke_opacity=0, contour=0))
        t = VGroup(*[ParametricFunction(lambda u, z=z: p(1.006 * r * np.cos(u), 1.006 * r * np.sin(u), z), t_range=[0, TAU], color=IVOIRE, stroke_width=4) for z in (h * 1.004, -h)])
        self.add_sound("grave")
        self.play(FadeIn(cy, t), run_time=0.7)
        self.wait(3.3)

        self.next_section("Voici un prisme à base triangulaire. Comptons ses arêtes.")
        self.play(FadeOut(cy, t), run_time=0.4)
        P, F = prisme(3, 1.45, 1.2)
        q = dessin(P, F, clair=0.42)
        self.play(FadeIn(q), run_time=0.6)
        self.play(Rotate(q, TAU / 3 + 0.35, axis=OUT, about_point=ORIGIN), run_time=3.2, rate_func=DOUX)
        self.wait(1.0)
