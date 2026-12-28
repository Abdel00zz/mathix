#! type animation
#! description {Trois séries de lancers d’un dé. La fréquence du six s’agite au début, puis les trois courbes se rejoignent sur la même hauteur.}
from manim import *
import random

config.frame_width = 8
config.frame_height = 5.4


class Frequence(Scene):
    def construct(self):
        n, p = 600, 1 / 6
        ax = Axes(x_range=[0, 640], y_range=[0, 0.62], x_length=6.9, y_length=4.3, tips=True,
                  axis_config={"include_ticks": False, "color": GRAY_B, "stroke_width": 2.5}).move_to([0.15, -0.05, 0])
        noms = VGroup(Tex("lancers", font_size=30, color=GRAY_A).next_to(ax.c2p(560, 0), DOWN, buff=0.18),
                      Tex("fréquence du six", font_size=30, color=GRAY_A).next_to(ax.c2p(0, 0.6), RIGHT, buff=0.3))
        self.add(ax, noms)

        def serie(graine):
            random.seed(graine)
            six, points = 0, []
            for k in range(1, n + 1):
                six += random.random() < p
                if k <= 60 or k % 5 == 0:
                    points.append(ax.c2p(k, min(0.6, six / k)))
            return points

        def trait(points, teinte, l=4):
            return VMobject(color=teinte, stroke_width=l).set_points_as_corners(points)

        teintes = [BLUE, GREEN, ORANGE]
        series = [serie(g) for g in (4, 11, 23)]
        t = ValueTracker(2)

        self.next_section("On lance un dé et on suit la \\textbf{fréquence du six}.")
        def tete(k):
            pts = series[k]
            m = max(2, min(len(pts), int(t.get_value())))
            return VGroup(trait(pts[:m], teintes[k]), GlowDot(pts[m - 1], radius=0.22, color=teintes[k]))
        un = always_redraw(lambda: tete(0))
        self.add(un)
        self.play(t.animate.set_value(60), run_time=3, rate_func=linear)

        self.next_section("Au début, elle s’agite. Puis elle \\textbf{se stabilise}.")
        self.play(t.animate.set_value(len(series[0])), run_time=2.6, rate_func=linear)

        self.next_section("Deux autres séries partent \\textbf{autrement}.")
        fixe = trait(series[0], teintes[0])
        self.add(fixe)
        self.remove(un)
        t.set_value(2)
        autres = always_redraw(lambda: VGroup(tete(1), tete(2)))
        self.add(autres)
        self.play(t.animate.set_value(len(series[1])), run_time=4, rate_func=linear)

        self.next_section("\\bleu{Toutes vont vers la même hauteur : c’est \\textbf{la probabilité} du six.}")
        ligne = DashedLine(ax.c2p(0, p), ax.c2p(620, p), color=YELLOW, stroke_width=5)
        self.play(Create(ligne), run_time=1.2)
        self.play(VShowPassingFlash(Line(ax.c2p(0, p), ax.c2p(620, p), color=YELLOW, stroke_width=12), time_width=0.6), run_time=1.2)
        self.wait(0.3)
