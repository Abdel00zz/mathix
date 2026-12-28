#! type animation
#! description {Mille personnes en points : dix sont malades. Le test s’allume pour les malades et pour quelques personnes saines. On rassemble les tests positifs.}
from manim import *

config.frame_width = 8
config.frame_height = 6.2


class Depistage(Scene):
    def construct(self):
        # Mille personnes : dix malades. Le test repère neuf malades et se trompe pour vingt personnes saines.
        lieu = lambda k: np.array([0.185 * (k % 40 - 19.5), 2.35 - 0.185 * (k // 40), 0])
        malades = [53, 148, 262, 377, 421, 508, 633, 745, 862, 931]
        erreurs = [17, 66, 109, 173, 211, 244, 299, 318, 356, 403, 466, 552, 587, 611, 668, 709, 784, 823, 897, 968]
        positifs = malades[:-1] + erreurs
        sains = VGroup(*[Dot(lieu(k), radius=0.058, color=BLUE_D) for k in range(1000) if k not in malades and k not in erreurs])
        d = {k: Dot(lieu(k), radius=0.058, color=BLUE_D) for k in malades + erreurs}
        self.add(sains, *d.values())

        self.next_section("Mille personnes. Les \\textbf{malades} sont rares.")
        self.wait(0.4)
        self.play(LaggedStart(*[d[k].animate.scale(1.5).set_color(RED) for k in malades], lag_ratio=0.15), run_time=1.8)

        self.next_section("On les teste toutes : certains tests sont \\textbf{positifs}.")
        ronds = {k: Circle(radius=0.15, color=YELLOW, stroke_width=3).move_to(lieu(k)) for k in positifs}
        self.play(LaggedStart(*[Create(ronds[k]) for k in sorted(positifs)], lag_ratio=0.08), run_time=2.6)

        self.next_section("On rassemble les \\textbf{tests positifs}.")
        rang = {k: q for q, k in enumerate(positifs)}
        def but(k):
            q = rang[k]
            return np.array([0.62 * (q % 10 - 4.5), 0.62 - 0.62 * (q // 10), 0])
        reste = d[malades[-1]]
        self.play(FadeOut(sains, reste), run_time=0.9)
        self.play(*[d[k].animate(path_arc=0.4).scale(2.4 if k in erreurs else 1.6).move_to(but(k)) for k in positifs],
                  *[ronds[k].animate(path_arc=0.4).scale(1.75).move_to(but(k)) for k in positifs], run_time=2)

        self.next_section("\\bleu{Parmi eux, les \\textbf{malades} sont-ils les plus nombreux ?}")
        self.play(LaggedStart(*[d[k].animate(rate_func=there_and_back).scale(1.3) for k in malades[:-1]], lag_ratio=0.1), run_time=1.6)
        self.wait(0.3)
