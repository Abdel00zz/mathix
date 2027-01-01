#! type animation
#! description {Une boule est tirée puis remise avec une nouvelle boule de la même couleur. Trois urnes pareilles au départ finissent très différentes.}
from manim import *
import random

config.frame_width = 8
config.frame_height = 6


class Polya(Scene):
    def bille(self, rouge, r=0.24):
        sombre, clair = (RED_E, RED_B) if rouge else (GRAY_E, GRAY_B)
        return Circle(radius=r, color=[sombre, clair], fill_opacity=1, stroke_width=0, sheen_direction=UL)

    def construct(self):
        fond = -2.4
        urne = lambda x: VMobject(color=GRAY_A, stroke_width=4).set_points_as_corners([[x - 1.12, fond + 3.1, 0], [x - 1.02, fond, 0], [x + 1.02, fond, 0], [x + 1.12, fond + 3.1, 0]])
        lieu = lambda x, k: np.array([x + 0.5 * (k % 4 - 1.5), fond + 0.28 + 0.5 * (k // 4), 0])
        milieu = urne(0)
        a, b = self.bille(True).move_to(lieu(0, 0)), self.bille(False).move_to(lieu(0, 1))
        self.add(milieu, a, b)

        self.next_section("Une rouge, une noire. On tire : \\textbf{rouge}.")
        self.wait(0.3)
        self.play(a.animate.move_to([0, 1.8, 0]).scale(1.5), run_time=1.2)

        self.next_section("On la remet, avec une nouvelle \\textbf{rouge}.")
        c = a.copy()
        self.play(c.animate.shift([0.9, 0, 0]), run_time=0.6)
        self.play(a.animate.move_to(lieu(0, 0)).scale(1 / 1.5), c.animate.move_to(lieu(0, 2)).scale(1 / 1.5), run_time=1.1)
        self.wait(0.3)

        self.next_section("Trois urnes \\textbf{pareilles} au départ. On recommence dix-huit fois.")
        self.play(FadeOut(milieu, a, b, c), run_time=0.5)
        xs = [-2.65, 0, 2.65]
        urnes = VGroup(*[urne(x) for x in xs])
        contenu = [[True, False] for _ in xs]
        self.play(FadeIn(urnes, *[self.bille(q).move_to(lieu(x, k)) for x in xs for k, q in enumerate([True, False])]), run_time=0.7)
        random.seed(2896)
        for tour in range(18):
            arrivent = []
            for x, l in zip(xs, contenu):
                l.append(random.choice(l))
                arrivent.append(FadeIn(self.bille(l[-1]).move_to(lieu(x, len(l) - 1)), shift=0.6 * DOWN))
            self.play(*arrivent, run_time=0.6 if tour < 3 else 0.26)

        self.next_section("\\bleu{Une couleur va-t-elle toujours prendre \\textbf{l’avantage} ?}")
        self.play(LaggedStart(*[u.animate.set_color(YELLOW) for u in urnes], lag_ratio=0.3), run_time=1.2)
        self.wait(0.3)
