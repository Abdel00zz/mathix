#! type animation
#! description {Trois djellabas, puis deux paires de babouches pour chacune : six chemins mènent à six tenues différentes.}
from manim import *

config.frame_width = 8
config.frame_height = 6.2


class Tenues(Scene):
    def djellaba(self, teinte, h=1.3):
        corps = Polygon([-0.3, 0.52, 0], [-0.5, 0.4, 0], [-0.56, -1, 0], [0.56, -1, 0], [0.5, 0.4, 0], [0.3, 0.52, 0], color=teinte, fill_opacity=1, stroke_width=0).set_sheen(-0.35, DOWN)
        manches = VGroup(*[Polygon([0.46 * s, 0.42, 0], [0.86 * s, -0.36, 0], [0.62 * s, -0.5, 0], [0.42 * s, -0.05, 0], color=teinte, fill_opacity=1, stroke_width=0).set_sheen(-0.35, DOWN) for s in (-1, 1)])
        capuche = VGroup(Ellipse(width=0.72, height=0.66, color=teinte, fill_opacity=1, stroke_width=0).shift([0, 0.66, 0]), Ellipse(width=0.42, height=0.42, color=BLACK, fill_opacity=0.9, stroke_width=0).shift([0, 0.62, 0]))
        fil = VGroup(Line([0, 0.38, 0], [0, -0.45, 0], color=WHITE, stroke_width=2).set_opacity(0.8), Line([-0.5, -0.9, 0], [0.5, -0.9, 0], color=WHITE, stroke_width=2).set_opacity(0.8))
        robe = VGroup(manches, corps)
        return VGroup(robe, capuche, fil).scale(h / 2)

    def babouches(self, teinte, l=0.8):
        def une():
            semelle = Ellipse(width=1, height=0.36, color=teinte, fill_opacity=1, stroke_width=0)
            bout = Polygon([0.3, 0.15, 0], [0.66, 0.24, 0], [0.38, -0.14, 0], color=teinte, fill_opacity=1, stroke_width=0)
            trou = Ellipse(width=0.42, height=0.17, color=BLACK, fill_opacity=0.75, stroke_width=0).shift([-0.2, 0.03, 0])
            return VGroup(semelle, bout, trou)
        return VGroup(une(), une().shift([0.08, -0.42, 0])).set_width(l).center()

    def construct(self):
        hauts, bas = [BLUE, TEAL_C, PURPLE_B], [YELLOW, ORANGE]
        depart = GlowDot([-3.55, 0, 0], radius=0.24, color=WHITE)
        ys = [2.05, 0, -2.05]
        robes = VGroup(*[self.djellaba(c).move_to([-1.75, y, 0]) for c, y in zip(hauts, ys)])
        self.add(depart)

        self.next_section("Trois djellabas : \\textbf{trois chemins} au départ.")
        voies = VGroup(*[Line([-3.45, 0, 0], [-2.5, y, 0], stroke_width=4, color=c) for c, y in zip(hauts, ys)])
        self.play(LaggedStart(*[AnimationGroup(Create(v), FadeIn(r, shift=0.3 * RIGHT)) for v, r in zip(voies, robes)], lag_ratio=0.45), run_time=2)

        self.next_section("Chaque djellaba s’accorde avec \\textbf{deux paires} de babouches.")
        paires, rameaux = VGroup(), VGroup()
        for y, c in zip(ys, hauts):
            for d, t in zip([0.5, -0.5], bas):
                paires.add(self.babouches(t).move_to([0.95, y + d, 0]))
                rameaux.add(Line([-1.0, y, 0], [0.42, y + d, 0], stroke_width=4, color=t))
        self.play(LaggedStart(*[AnimationGroup(Create(r), FadeIn(p, shift=0.3 * RIGHT)) for r, p in zip(rameaux, paires)], lag_ratio=0.25), run_time=2.6)

        self.next_section("On suit un chemin : il donne \\textbf{une tenue}.")
        tenues = VGroup()
        for k in range(6):
            i, j = divmod(k, 2)
            y = ys[i] + [0.5, -0.5][j]
            tenues.add(VGroup(self.djellaba(hauts[i], 0.62).move_to([2.75, y, 0]), self.babouches(bas[j], 0.4).move_to([3.4, y - 0.1, 0])))
        for k in range(6):
            i, j = divmod(k, 2)
            route = VMobject().set_points_as_corners([[-3.55, 0, 0], [-2.5, ys[i], 0], [-1.0, ys[i], 0], [0.42, ys[i] + [0.5, -0.5][j], 0], [2.4, ys[i] + [0.5, -0.5][j], 0]]).set_stroke(WHITE, 9)
            self.play(VShowPassingFlash(route, time_width=0.7), FadeIn(tenues[k], scale=0.6, rate_func=lambda t: smooth(max(0, 2 * t - 1))), run_time=1.3 if k == 0 else 0.6)

        self.next_section("\\bleu{Trois choix, \\textbf{puis} deux choix : six tenues, sans oubli ni doublon.}")
        cadres = VGroup(*[SurroundingRectangle(t, color=YELLOW, buff=0.07, stroke_width=2.5, corner_radius=0.08) for t in tenues])
        self.play(LaggedStart(*[Create(c) for c in cadres], lag_ratio=0.15), run_time=1.5)
        self.wait(0.4)
