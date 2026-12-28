#! type animation
#! description {Ligne brisée de l’intensité : elle monte de 0 à 4 en deux heures, reste à 4 pendant deux heures, puis redescend à 0. À droite, un pluviomètre se remplit.}
from manim import *

config.frame_width = 8
config.frame_height = 5.4


class Pluie(Scene):
    def construct(self):
        r = lambda t: 2 * t if t < 2 else (4 if t < 4 else 12 - 2 * t)
        H = lambda t: t * t if t < 2 else (4 + 4 * (t - 2) if t < 4 else 16 - (6 - t) ** 2)
        ax = Axes(x_range=[0, 6.8, 2], y_range=[0, 4.8, 2], x_length=5.2, y_length=4, tips=True,
                  axis_config={"color": GRAY_B, "stroke_width": 2.5, "include_numbers": True, "font_size": 36}).move_to([-0.98, 0.08, 0])
        grille = VGroup(*[Line(ax.c2p(i, 0), ax.c2p(i, 4)) for i in range(1, 7)], *[Line(ax.c2p(0, j), ax.c2p(6, j)) for j in range(1, 5)]).set_stroke(BLUE_E, 1.5, 0.75)
        noms = VGroup(Text("heures", font_size=26, color=GRAY_A).next_to(ax.c2p(6.5, 0), UP, buff=0.14).shift(0.25 * RIGHT), Text("mm par heure", font_size=26, color=GRAY_A).next_to(ax.c2p(0, 4.7), RIGHT, buff=0.18))
        ligne = VMobject(color=WHITE, stroke_width=6).set_points_as_corners([ax.c2p(x, r(x)) for x in (0, 2, 4, 5.9999)])
        t = ValueTracker(0)

        def aire():
            u = t.get_value()
            if u < 0.01:
                return VMobject()
            hauts = [ax.c2p(x, r(x)) for x in (0, 2, 4) if x < u] + [ax.c2p(u, r(u))]
            return Polygon(*hauts, ax.c2p(u, 0), stroke_width=0, color=[BLUE_E, BLUE], fill_opacity=[0.3, 0.85], sheen_direction=UP)

        x0, large, fond, k = 3.2, 1.05, -1.82, 2.5 / 16
        verre = VMobject(color=GRAY_A, stroke_width=4).set_points_as_corners([[x0 - large / 2, fond + 3, 0], [x0 - large / 2, fond, 0], [x0 + large / 2, fond, 0], [x0 + large / 2, fond + 3, 0]])

        def eau():
            h = max(0.001, k * H(t.get_value()))
            y = fond + 0.04 + h
            return VGroup(Rectangle(width=large - 0.08, height=h, stroke_width=0, color=[BLUE_E, BLUE], fill_opacity=0.9, sheen_direction=UP).move_to([x0, y - h / 2, 0]),
                          Line([x0 - large / 2 + 0.05, y, 0], [x0 + large / 2 - 0.05, y, 0], color=BLUE_B, stroke_width=4).set_glow(0.14, 0.5))

        # Une goutte tombe chaque fois que la même quantité d'eau est tombée : elles se serrent quand il pleut fort.
        n = 48
        instants = []
        for j in range(n):
            g, d = 0.0, 6.0
            for _ in range(30):
                m = (g + d) / 2
                if H(m) < 16 * (j + 0.5) / n:
                    g = m
                else:
                    d = m
            instants.append(g)

        def gouttes():
            u, l = t.get_value(), VGroup()
            for j, s in enumerate(instants):
                age = (u - s) / 0.38
                if 0 < age < 1:
                    bas, haut = fond + k * H(u) + 0.12, 2.6
                    y = haut - (haut - bas) * age ** 1.5
                    x = x0 + 0.36 * np.sin(2.4 * j)
                    l.add(Line([x, y + 0.26, 0], [x, y, 0], color=[BLUE_E, BLUE_A], stroke_width=6, sheen_direction=DOWN))
            return l

        curseur = always_redraw(lambda: VGroup(
            Line(ax.c2p(t.get_value(), 0), ax.c2p(t.get_value(), r(t.get_value())), color=YELLOW, stroke_width=4).set_glow(0.2, 0.6),
            GlowDot(ax.c2p(t.get_value(), r(t.get_value())), radius=0.3)))
        self.add(grille, always_redraw(aire), ax, noms, ligne, always_redraw(eau), verre, always_redraw(gouttes), curseur)
        self.next_section("La courbe monte : la pluie devient \\textbf{plus forte}.")
        self.play(t.animate.set_value(2), run_time=3, rate_func=linear)
        self.next_section("Elle reste haute : il pleut fort, \\textbf{sans changer}.")
        self.play(t.animate.set_value(4), run_time=3, rate_func=linear)
        self.next_section("Elle descend : la pluie \\textbf{faiblit}, puis s’arrête.")
        self.play(t.animate.set_value(6), run_time=3, rate_func=linear)
        self.play(FadeOut(curseur), run_time=0.4)
        self.wait(0.6)
