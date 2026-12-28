#! type animation
#! description {Des billes descendent une planche à clous. À chaque clou, elles partent à gauche ou à droite. Au bas, elles s’entassent surtout au milieu.}
from manim import *
import random

config.frame_width = 8
config.frame_height = 7


class Galton(Scene):
    def construct(self):
        n, dx, dy, y0 = 6, 0.92, 0.5, 2.55
        clous = VGroup(*[Dot([dx * (k - r / 2), y0 - dy * r, 0], radius=0.075, color=GRAY_A) for r in range(n) for k in range(r + 1)])
        fond, bas = -3.3, y0 - dy * n + 0.12
        murs = VGroup(*[Line([dx * (k - n / 2 - 0.5), fond, 0], [dx * (k - n / 2 - 0.5), bas, 0], color=GRAY_C, stroke_width=3) for k in range(n + 2)],
                      Line([-dx * (n / 2 + 0.5), fond, 0], [dx * (n / 2 + 0.5), fond, 0], color=GRAY_C, stroke_width=3))
        self.add(clous, murs)
        r = 0.088
        random.seed(37)
        piles = [0] * (n + 1)

        def route(choix):
            """Le chemin d'une bille : un rebond au-dessus de chaque clou, puis sa place dans la case."""
            pts, k = [np.array([0, y0 + 0.75, 0])], 0
            for q, c in enumerate(choix):
                pts.append(np.array([dx * (k - q / 2), y0 - dy * q + 0.18, 0]))
                k += c
            pts.append(np.array([dx * (k - n / 2), bas, 0]))
            t = piles[k]
            piles[k] += 1
            pts.append(np.array([dx * (k - n / 2) + (t % 4 - 1.5) * 0.205, fond + 0.1 + 0.19 * (t // 4), 0]))
            return VMobject().set_points_smoothly(pts)

        def bille(c=ORANGE, taille=r):
            return Circle(radius=taille, color=[c, WHITE], fill_opacity=1, stroke_width=0, sheen_direction=UL).move_to([0, y0 + 0.75, 0])

        self.next_section("À chaque clou, la bille part à \\textbf{gauche} ou à \\textbf{droite}.")
        premiere = bille(YELLOW, 0.13)
        chemin = route([1, 0, 1, 1, 0, 1])
        trace = TracedPath(premiere.get_center, stroke_color=YELLOW, stroke_width=3)
        self.add(trace, premiere)
        self.play(MoveAlongPath(premiere, chemin), run_time=3.6, rate_func=linear)
        self.wait(0.3)

        self.next_section("Chaque clou est une nouvelle épreuve, \\textbf{sans mémoire}.")
        self.play(FadeOut(trace), premiere.animate.scale(r / 0.13).set_color(ORANGE), run_time=0.5)
        for choix in ([0, 1, 1, 0, 0, 1], [1, 1, 0, 1, 0, 0]):
            b = bille()
            self.play(MoveAlongPath(b, route(choix)), run_time=1.6, rate_func=linear)

        self.next_section("On en lâche beaucoup d’autres.")
        lot = [bille() for _ in range(97)]
        self.play(LaggedStart(*[MoveAlongPath(b, route([int(random.random() < 0.5) for _ in range(n)]), rate_func=linear) for b in lot], lag_ratio=0.035), run_time=7)

        self.next_section("\\bleu{Beaucoup de chemins mènent \\textbf{au milieu}, très peu mènent \\textbf{aux bords}.}")
        for choix, c in (([0, 1, 0, 1, 1, 0], YELLOW), ([1, 0, 0, 1, 0, 1], YELLOW), ([1, 1, 1, 1, 1, 1], RED)):
            k, pts = 0, [[0, y0 + 0.6, 0]]
            for q, s in enumerate(choix):
                pts.append([dx * (k - q / 2), y0 - dy * q + 0.14, 0])
                k += s
            pts.append([dx * (k - n / 2), bas - 0.2, 0])
            self.play(VShowPassingFlash(VMobject().set_points_smoothly(pts).set_stroke(c, 9), time_width=0.9), run_time=1.1)
        self.wait(0.2)
