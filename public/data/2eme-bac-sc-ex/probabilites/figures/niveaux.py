#! type animation
#! description {Deux cuves séparées par une paroi : A d’un côté, son contraire de l’autre. L’eau monte à la part de B. Quand les niveaux sont égaux, retirer la paroi ne change rien.}
from manim import *

config.frame_width = 8
config.frame_height = 5.6


class Niveaux(Scene):
    def construct(self):
        g, m, d, sol, haut = -3.1, -0.7, 3.1, -1.85, 3.9
        verre = VMobject(color=GRAY_A, stroke_width=5).set_points_as_corners([[g, sol + haut, 0], [g, sol, 0], [d, sol, 0], [d, sol + haut, 0]])
        paroi = Line([m, sol, 0], [m, sol + haut, 0], color=ORANGE, stroke_width=7)
        noms = VGroup(MathTex("A", font_size=50).move_to([(g + m) / 2, sol - 0.45, 0]), MathTex(r"\overline{A}", font_size=50).move_to([(m + d) / 2, sol - 0.4, 0]))
        a, b = ValueTracker(0.001), ValueTracker(0.001)

        def eau(x1, x2, h):
            r = Rectangle(width=x2 - x1, height=max(0.001, h), stroke_width=0, color=[BLUE_E, BLUE], fill_opacity=0.9, sheen_direction=UP).move_to([(x1 + x2) / 2, sol + h / 2, 0])
            return VGroup(r, Line([x1, sol + h, 0], [x2, sol + h, 0], color=BLUE_B, stroke_width=4))
        cuves = always_redraw(lambda: VGroup(eau(g, m, a.get_value()), eau(m, d, b.get_value())))
        lettre = always_redraw(lambda: VGroup(
            MathTex("B", font_size=46).set_opacity(min(1, a.get_value() * 2)).move_to([(g + m) / 2, sol + max(0.35, a.get_value() / 2), 0]),
            MathTex("B", font_size=46).set_opacity(min(1, b.get_value() * 2)).move_to([(m + d) / 2, sol + max(0.35, b.get_value() / 2), 0])))
        self.add(cuves, lettre, verre, paroi, noms)

        self.next_section("Une cuve pour $A$, une pour son contraire. L’eau montre \\textbf{la part de $B$}.")
        self.play(a.animate.set_value(3), b.animate.set_value(1.2), run_time=2.2)
        self.wait(0.3)

        self.next_section("Niveaux différents : savoir $A$ \\textbf{change} la chance de $B$.")
        moyen = (3 * (m - g) + 1.2 * (d - m)) / (d - g)
        self.play(paroi.animate.shift([0, 5.4, 0]), run_time=0.9)
        self.play(a.animate.set_value(moyen), b.animate.set_value(moyen), run_time=1.6, rate_func=ease_out_elastic)
        self.wait(0.4)

        self.next_section("Niveaux égaux : on retire la paroi, \\textbf{rien ne bouge}.")
        self.play(paroi.animate.shift([0, -5.4, 0]), run_time=0.9)
        self.wait(0.4)
        self.play(paroi.animate.shift([0, 5.4, 0]), run_time=1.1)
        self.wait(0.5)

        self.next_section("\\bleu{Même niveau des deux côtés : $A$ et $B$ sont \\textbf{indépendants}.}")
        eclat = Line([g, sol + moyen, 0], [d, sol + moyen, 0], color=YELLOW, stroke_width=12)
        self.play(VShowPassingFlash(eclat, time_width=0.8), run_time=1.4)
        self.wait(0.3)
