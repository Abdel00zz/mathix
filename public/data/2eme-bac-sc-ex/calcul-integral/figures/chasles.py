#! type animation
#! description {L’aire sous une courbe, balayée de a vers b, remplit un réservoir. On coupe en c : le niveau final ne change pas.}
from manim import *

config.frame_width = 8
config.frame_height = 5.6


class Chasles(Scene):
    def construct(self):
        a, b = 0.6, 5.8
        f = lambda x: 2 + np.sin(1.1 * x)
        F = lambda x: 2 * x - np.cos(1.1 * x) / 1.1
        s, c = ValueTracker(a), ValueTracker(b)

        ax = Axes(x_range=[0, 6.4], y_range=[0, 3.6], x_length=5.3, y_length=4.1, tips=True,
                  axis_config={"include_ticks": False, "color": GRAY_B, "stroke_width": 2.5}).move_to([-0.98, 0.12, 0])
        grille = VGroup(*[Line(ax.c2p(i, 0), ax.c2p(i, 3.4)) for i in range(1, 7)],
                        *[Line(ax.c2p(0, j), ax.c2p(6.1, j)) for j in range(1, 4)]).set_stroke(BLUE_E, 1.5, 0.55)
        courbe = ax.plot(f, x_range=[0.12, 6.1], stroke_width=5).set_color_by_gradient(WHITE, BLUE_B)
        ligne = ax.c2p(0, 0)[1] - 0.46  # les lettres reposent sur la même ligne

        def lettre(n, x, teinte=WHITE):
            m = MathTex(n, font_size=42, color=teinte)
            return m.move_to([ax.c2p(x, 0)[0], ligne + m.height / 2, 0])

        noms = VGroup(lettre("a", a), lettre("b", b))

        # Le réservoir : son niveau est l'aire déjà balayée.
        fond, large, haut, x0 = -1.93, 1.0, 4.1, 3.12
        k = haut * 0.88 / (F(b) - F(a))
        verre = VMobject(color=GRAY_A, stroke_width=4).set_points_as_corners(
            [[x0 - large / 2, fond + haut, 0], [x0 - large / 2, fond, 0], [x0 + large / 2, fond, 0], [x0 + large / 2, fond + haut, 0]])
        y = lambda x: fond + 0.04 + k * (F(x) - F(a))

        def eau(g, d, teintes):
            h = max(0.001, y(d) - y(g))
            r = Rectangle(width=large - 0.08, height=h, stroke_width=0, color=teintes, fill_opacity=0.9, sheen_direction=UP).move_to([x0, y(g) + h / 2, 0])
            vague = Line([x0 - large / 2 + 0.05, y(d), 0], [x0 + large / 2 - 0.05, y(d), 0], color=teintes[1], stroke_width=3)
            return VGroup(r, vague) if d - g > 0.002 else VGroup()

        def aire(g, d, teintes):
            return ax.get_area(courbe, x_range=[g, d], color=teintes, opacity=[0.25, 0.8], sheen_direction=UP) if d - g > 0.002 else VMobject()

        bleu, feu = [BLUE_E, BLUE], [MAROON, ORANGE]
        v, w = s.get_value, c.get_value
        un = always_redraw(lambda: aire(a, min(v(), w()), bleu))
        deux = always_redraw(lambda: aire(w(), max(v(), w()), feu))
        eau_un = always_redraw(lambda: eau(a, min(v(), w()), bleu))
        eau_deux = always_redraw(lambda: eau(w(), max(v(), w()), feu))
        rayon = always_redraw(lambda: VGroup(
            Line(ax.c2p(v(), 0), ax.c2p(v(), f(v())), color=YELLOW, stroke_width=4).set_glow(0.22, 0.7),
            GlowDot(ax.c2p(v(), f(v())), radius=0.26)))
        self.add(grille, un, deux, eau_un, eau_deux, ax, courbe, noms, verre)

        self.next_section("On balaie l’aire de $a$ à $b$ : elle \\textbf{remplit} le réservoir.")
        self.play(FadeIn(rayon), run_time=0.4)
        self.play(s.animate.set_value(b), run_time=3.2)
        repere = DashedLine([x0 - 0.75, y(b), 0], [x0 + 0.72, y(b), 0], color=YELLOW, stroke_width=4)
        self.play(FadeOut(rayon), Create(repere), run_time=0.6)
        self.play(Flash([x0 + 0.72, y(b), 0], color=YELLOW, line_length=0.12), run_time=0.7)

        self.next_section("On recommence, en s’arrêtant en $c$ : \\textbf{le premier morceau}.")
        self.play(FadeOut(un, eau_un), run_time=0.5)
        s.set_value(a)
        c.set_value(2.6)
        coupe = always_redraw(lambda: VGroup(
            DashedLine(ax.c2p(w(), 0), ax.c2p(w(), f(w())), color=WHITE, stroke_width=4),
            lettre("c", w(), YELLOW)))
        self.add(un, eau_un)
        self.play(FadeIn(coupe, rayon), run_time=0.5)
        self.play(s.animate.set_value(2.6), run_time=1.8)

        self.next_section("On repart de $c$ : \\textbf{le second morceau} se pose dessus.")
        self.wait(0.3)
        self.play(s.animate.set_value(b), run_time=2.2)
        self.play(FadeOut(rayon), run_time=0.3)
        eclat = Line([x0 - 0.75, y(b), 0], [x0 + 0.72, y(b), 0], color=YELLOW, stroke_width=10)
        self.play(VShowPassingFlash(eclat, time_width=1), run_time=0.9)

        self.next_section("\\bleu{Où que l’on coupe, le niveau final est \\textbf{le même}.}")
        self.play(c.animate.set_value(4.8), run_time=1.8)
        self.play(c.animate.set_value(1.5), run_time=2.4)
        self.play(c.animate.set_value(3.3), run_time=1.6)
        self.play(VShowPassingFlash(eclat.copy(), time_width=1), run_time=0.9)
        self.wait(0.4)
