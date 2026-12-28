#! type figure
#! description {Deux courbes qui se coupent aux abscisses 1 et e. Une région est coloriée en bleu entre 1 et e, une autre en orange entre e et t.}
from manim import *

config.frame_width = 8
config.frame_height = 5.6


class Deux(Scene):
    def construct(self):
        f = lambda x: np.log(x) / x
        g = lambda x: np.log(x) ** 2 / x
        t = 4.4817
        ax = Axes(x_range=[0, 6.3], y_range=[-0.2, 0.68], x_length=7, y_length=5.1, tips=True, axis_config={"include_ticks": False, "color": GRAY_B, "stroke_width": 2.5}).shift(0.25 * RIGHT)
        cf = ax.plot(f, x_range=[0.86, 5.8], color=BLUE, stroke_width=5)
        cg = ax.plot(g, x_range=[0.56, 5.8], color=WHITE, stroke_width=5)
        bleue = ax.get_area(cf, x_range=[1, np.e], bounded_graph=cg, color=BLUE, opacity=0.65)
        orange = ax.get_area(cg, x_range=[np.e, t], bounded_graph=cf, color=ORANGE, opacity=0.65)
        traits = VGroup(*[DashedLine(ax.c2p(x, 0), ax.c2p(x, g(x)), color=GRAY_B, stroke_width=3) for x in (np.e, t)])
        bas = ax.c2p(0, 0)[1] - 0.42

        def lettre(n, x):
            m = MathTex(n, font_size=44)
            return m.move_to([ax.c2p(x, 0)[0], bas + m.height / 2, 0])

        noms = VGroup(lettre("1", 1.12), lettre("e", np.e), lettre("t", t), lettre("O", -0.0).shift(0.24 * LEFT),
                      MathTex(r"\Gamma_1", font_size=46, color=BLUE).move_to(ax.c2p(5.55, 0.245)), MathTex(r"\Gamma_2", font_size=46).move_to(ax.c2p(5.55, 0.6)))
        grille = VGroup(*[Line(ax.c2p(i, -0.17), ax.c2p(i, 0.62)) for i in range(1, 7)], *[Line(ax.c2p(0, j / 5), ax.c2p(6, j / 5)) for j in (1, 2, 3)]).set_stroke(BLUE_E, 1.5, 0.55)
        self.add(grille, bleue, orange, ax, traits, cf, cg, noms)
