#! type animation
#! description {Un rectangle fin tourne autour de l’axe et dessine un disque. Une pile de disques, de plus en plus fins, devient un solide.}
from manim import *

config.frame_width = 8
config.frame_height = 6


class Volume(ThreeDScene):
    def construct(self):
        a, b = -2.7, 2.7
        f = lambda x: 1.4 + 0.58 * np.sin(1.15 * x + 0.5)
        self.set_camera_orientation(phi=72 * DEGREES, theta=-62 * DEGREES, zoom=1.02)
        axe = Arrow3D([-3.6, 0, 0], [3.8, 0, 0], color=GRAY_B, thickness=0.015)
        courbe = ParametricFunction(lambda x: np.array([x, 0, f(x)]), t_range=[a, b], color=YELLOW, stroke_width=7)
        contour = [np.array([x, 0, f(x)]) for x in np.linspace(a, b, 40)]
        region = Polygon([a, 0, 0], *contour, [b, 0, 0], color=BLUE, stroke_width=0, fill_opacity=0.35)
        self.add(axe, region, courbe)

        def rectangles(n):
            p = (b - a) / n
            return [(a + i * p, a + (i + 1) * p, f(a + (i + 0.5) * p)) for i in range(n)]

        def disque(g, d, r, angle=TAU, bords=(0, 1), tours=30):
            """Ce que balaie le rectangle posé sur l’axe entre g et d, de hauteur r."""
            tour = Surface(lambda u, w: np.array([g + (d - g) * u, r * np.sin(w), r * np.cos(w)]), u_range=[0, 1], v_range=[0, angle], resolution=(1, tours), checkerboard_colors=[BLUE_D, BLUE_D], fill_opacity=1, stroke_width=0)
            faces = [Surface(lambda u, w, x=x: np.array([x, r * u * np.sin(w), r * u * np.cos(w)]), u_range=[0, 1], v_range=[0, angle], resolution=(1, tours), checkerboard_colors=[BLUE_D, BLUE_D], fill_opacity=1, stroke_width=0) for x in [(g, d)[i] for i in bords]]
            return VGroup(*faces, tour)

        def solide(n):
            # Une face cachée entre deux disques ne se dessine pas.
            l = rectangles(n)
            return VGroup(*[disque(*x, bords=(0, 1) if i == 0 else (1,) if i == n - 1 or l[i + 1][2] < x[2] else ()) for i, x in enumerate(l)])

        self.next_section("Sous la courbe, un \\textbf{rectangle fin}.")
        g, d, r = rectangles(8)[3]
        fin = Polygon([g, 0, 0], [g, 0, r], [d, 0, r], [d, 0, 0], color=ORANGE, stroke_width=5, fill_opacity=0.85)
        self.play(FadeIn(fin), run_time=0.9)
        self.wait(0.7)

        self.next_section("Il tourne autour de l’axe : il dessine un \\textbf{disque}.")
        angle = ValueTracker(0.02)
        seul = always_redraw(lambda: disque(g, d, r, angle.get_value()))
        tourne = lambda x, y, z: np.array([x, z * np.sin(angle.get_value()), z * np.cos(angle.get_value())])
        lame = always_redraw(lambda: Polygon(tourne(g, 0, 0), tourne(g, 0, r), tourne(d, 0, r), tourne(d, 0, 0), color=ORANGE, stroke_width=5, fill_opacity=0.9))
        self.remove(fin)
        self.add(seul, lame)
        self.play(angle.animate.set_value(TAU), run_time=3.4, rate_func=smooth)
        self.wait(0.4)

        self.next_section("Tous les rectangles tournent : on obtient une \\textbf{pile de disques}.")
        pile = VGroup(*[disque(*x) for x in rectangles(8)])
        self.play(FadeOut(region, lame), LaggedStart(*[FadeIn(x) for x in pile], lag_ratio=0.25), run_time=2.4)
        self.remove(seul)
        self.wait(0.5)

        self.next_section("\\bleu{Des disques plus fins : la pile devient \\textbf{le solide}.}")
        for n in (16, 40):
            neuve = solide(n)
            self.play(FadeIn(neuve), FadeOut(pile), run_time=0.8)
            pile = neuve
            self.wait(0.25)
        lisse = VGroup(
            Surface(lambda u, w: np.array([u, f(u) * np.sin(w), f(u) * np.cos(w)]), u_range=[a, b], v_range=[0, TAU], resolution=(18, 36), checkerboard_colors=[BLUE_D, BLUE_E], fill_opacity=1, stroke_width=0),
            *[Surface(lambda u, w, x=x: np.array([x, u * np.sin(w), u * np.cos(w)]), u_range=[0, f(x)], v_range=[0, TAU], resolution=(1, 36), checkerboard_colors=[BLUE_D, BLUE_D], fill_opacity=1, stroke_width=0) for x in (a, b)])
        self.play(FadeIn(lisse), FadeOut(pile, courbe), run_time=0.9)
        self.move_camera(phi=68 * DEGREES, theta=-40 * DEGREES, run_time=2.6)
        self.wait(0.6)
