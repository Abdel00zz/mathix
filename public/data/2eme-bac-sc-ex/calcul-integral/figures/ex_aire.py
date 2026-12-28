#! type animation
#! description {La région entre la courbe et la droite se colorie jusqu’à une abscisse lambda qui avance vers la droite. Un réservoir recueille cette aire.}
from manim import *

config.frame_width = 8
config.frame_height = 5.6


class Aire(Scene):
    def construct(self):
        f = lambda x: x + x * np.exp(-x)
        aire_de = lambda x: 1 - (1 + x) * np.exp(-x)
        ax = Axes(x_range=[0, 4.5], y_range=[0, 4.4], x_length=5.3, y_length=4.7, tips=True,
                  axis_config={"include_ticks": False, "color": GRAY_B, "stroke_width": 2.5}).move_to([-1.05, 0.17, 0])
        grille = VGroup(*[Line(ax.c2p(i, 0), ax.c2p(i, 4.1)) for i in range(1, 5)], *[Line(ax.c2p(0, j), ax.c2p(4.2, j)) for j in range(1, 5)]).set_stroke(BLUE_E, 1.5, 0.55)
        courbe = ax.plot(f, x_range=[0, 4.1], color=BLUE, stroke_width=6)
        droite = ax.plot(lambda x: x, x_range=[0, 4.25], color=WHITE, stroke_width=4)
        noms = VGroup(MathTex(r"\mathcal C", font_size=44, color=BLUE).move_to(ax.c2p(0.85, 1.8)), MathTex(r"(\Delta)", font_size=38).move_to(ax.c2p(3.1, 2.38)))
        l = ValueTracker(0.02)
        v = l.get_value
        region = always_redraw(lambda: ax.get_area(courbe, x_range=[0, v()], bounded_graph=droite, color=YELLOW, opacity=0.75))
        trait = always_redraw(lambda: VGroup(
            DashedLine(ax.c2p(v(), 0), ax.c2p(v(), v()), color=GRAY_B, stroke_width=3),
            Line(ax.c2p(v(), v()), ax.c2p(v(), f(v())), color=YELLOW, stroke_width=6).set_glow(0.24, 0.8)))
        nom = always_redraw(lambda: MathTex(r"\lambda", font_size=44, color=YELLOW).next_to(ax.c2p(v(), 0), DOWN, buff=0.14))

        x0, large, fond, haut = 3.2, 1.05, -2.18, 4.4
        verre = VMobject(color=GRAY_A, stroke_width=4).set_points_as_corners([[x0 - large / 2, fond + haut, 0], [x0 - large / 2, fond, 0], [x0 + large / 2, fond, 0], [x0 + large / 2, fond + haut, 0]])

        def eau():
            h = max(0.001, 3.6 * aire_de(v()))
            y = fond + 0.04 + h
            return VGroup(Rectangle(width=large - 0.08, height=h, stroke_width=0, color=[ORANGE, YELLOW], fill_opacity=0.85, sheen_direction=UP).move_to([x0, y - h / 2, 0]),
                          Line([x0 - large / 2 + 0.05, y, 0], [x0 + large / 2 - 0.05, y, 0], color=YELLOW_A, stroke_width=4).set_glow(0.14, 0.5))

        self.add(grille, region, ax, droite, courbe, noms, trait, nom, always_redraw(eau), verre)
        self.next_section("On colorie entre la courbe et la droite, jusqu’à $\\lambda$.")
        self.play(l.animate.set_value(1.4), run_time=2.6, rate_func=linear)
        self.next_section("$\\lambda$ avance : la bande devient \\textbf{de plus en plus fine}.")
        self.play(l.animate.set_value(2.8), run_time=2.9, rate_func=linear)
        self.next_section("Le réservoir se remplit de moins en moins vite. \\bleu{Finira-t-il par déborder ?}")
        self.play(l.animate.set_value(4.05), run_time=2.8, rate_func=linear)
        self.wait(0.8)
