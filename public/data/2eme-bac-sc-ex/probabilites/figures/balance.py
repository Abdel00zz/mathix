#! type animation
#! description {Des poids posés sur une règle. Le pivot glisse jusqu’au point où la règle reste droite. Les poids s’écartent ensuite sans déplacer ce point.}
from manim import *

config.frame_width = 8
config.frame_height = 5


class Balance(Scene):
    def construct(self):
        y0, pas = -0.75, 1.05
        X = lambda v: pas * (v - 3)
        poids = {1: 2, 2: 3, 3: 1, 5: 2}  # le centre d'équilibre est 2,5
        centre = sum(v * m for v, m in poids.items()) / sum(poids.values())
        p, ecart = ValueTracker(4), ValueTracker(0)

        def angle():
            # La règle penche du côté le plus lourd, sans toucher le sol.
            return 0.13 * math.tanh(1.6 * (p.get_value() - centre))

        def regle():
            pivot = np.array([X(p.get_value()), y0, 0])
            g = VGroup(RoundedRectangle(width=7.3, height=0.14, corner_radius=0.05, stroke_width=0, color=[GRAY_C, GRAY_A], fill_opacity=1).move_to([0, y0 + 0.07, 0]))
            for v in range(0, 7):
                g.add(Line([X(v), y0 + 0.14, 0], [X(v), y0 + 0.0, 0], color=BLACK, stroke_width=2))
            k = 1 + ecart.get_value()
            for v, m in poids.items():
                x = X(centre + (v - centre) * k)
                for q in range(m):
                    g.add(RoundedRectangle(width=0.66, height=0.44, corner_radius=0.07, stroke_width=0, color=[BLUE_E, BLUE_B], fill_opacity=1, sheen_direction=UP).move_to([x, y0 + 0.38 + 0.48 * q, 0]))
            return g.rotate(angle(), about_point=pivot)

        def pied():
            x = X(p.get_value())
            return Polygon([x, y0, 0], [x - 0.34, y0 - 0.66, 0], [x + 0.34, y0 - 0.66, 0], color=YELLOW, fill_opacity=1, stroke_width=0)

        sol = Line([-3.8, y0 - 0.68, 0], [3.8, y0 - 0.68, 0], color=GRAY_C, stroke_width=3)
        self.add(sol, always_redraw(pied), always_redraw(regle))

        self.next_section("Chaque valeur pèse selon \\textbf{sa probabilité}. Ici, la règle penche.")
        self.wait(1.4)

        self.next_section("On déplace le pivot : la règle se redresse.")
        self.play(p.animate.set_value(1.6), run_time=2)
        self.play(p.animate.set_value(centre), run_time=1.6)
        halo = GlowDot([X(centre), y0, 0], radius=0.5, color=YELLOW)
        self.play(FadeIn(halo), run_time=0.5)

        self.next_section("Un seul point équilibre tout : c’est \\textbf{l’espérance}.")
        self.play(halo.animate(rate_func=there_and_back).scale(1.5), run_time=1.2)
        self.wait(0.4)

        self.next_section("\\bleu{Les poids s’écartent : même équilibre, mais \\textbf{la dispersion} grandit.}")
        self.play(ecart.animate.set_value(0.32), run_time=1.6)
        self.play(ecart.animate.set_value(-0.5), run_time=1.8)
        self.play(ecart.animate.set_value(0.32), run_time=1.6)
        self.wait(0.2)
