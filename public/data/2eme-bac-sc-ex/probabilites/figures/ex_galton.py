#! type animation
#! description {Une bille descend une planche à clous de quatre rangées et tombe dans une case numérotée de 0 à 4. Deux chemins différents mènent à la même case.}
from manim import *

config.frame_width = 8
config.frame_height = 6.6


class Planche(Scene):
    def construct(self):
        n, dx, dy, y0 = 4, 1.35, 0.95, 2.4
        clou = lambda r, k: np.array([dx * (k - r / 2), y0 - dy * r, 0])
        clous = VGroup(*[Dot(clou(r, k), radius=0.1, color=GRAY_A) for r in range(n) for k in range(r + 1)])
        fond, bas = -2.45, y0 - dy * n + 0.25
        murs = VGroup(*[Line([dx * (k - n / 2 - 0.5), fond, 0], [dx * (k - n / 2 - 0.5), bas, 0], color=GRAY_C, stroke_width=3) for k in range(n + 2)],
                      Line([-dx * (n / 2 + 0.5), fond, 0], [dx * (n / 2 + 0.5), fond, 0], color=GRAY_C, stroke_width=3))
        cases = VGroup(*[MathTex(str(k), font_size=44, color=GRAY_A).move_to([dx * (k - n / 2), fond - 0.4, 0]) for k in range(n + 1)])
        self.add(clous, murs, cases)

        def route(choix):
            pts, k = [np.array([0, y0 + 0.7, 0])], 0
            for q, c in enumerate(choix):
                pts.append(clou(q, k) + np.array([0, 0.24, 0]))
                k += c
            pts.append(np.array([dx * (k - n / 2), bas, 0]))
            pts.append(np.array([dx * (k - n / 2), fond + 0.17, 0]))
            return VMobject().set_points_smoothly(pts)

        def lache(choix, teinte, duree):
            b = Circle(radius=0.16, color=[teinte, WHITE], fill_opacity=1, stroke_width=0, sheen_direction=UL).move_to([0, y0 + 0.7, 0])
            t = TracedPath(b.get_center, stroke_color=teinte, stroke_width=4)
            self.add(t, b)
            self.play(MoveAlongPath(b, route(choix)), run_time=duree, rate_func=linear)
            return VGroup(t, b)

        self.next_section("À chaque clou : gauche ou droite, une chance sur deux.")
        un = lache([1, 0, 1, 1], YELLOW, 3.2)

        self.next_section("Trois fois à droite : la bille finit en \\textbf{case 3}.")
        self.play(Indicate(cases[3], color=YELLOW, scale_factor=1.6), run_time=1.2)
        self.play(FadeOut(un), run_time=0.4)

        self.next_section("Deux chemins \\textbf{différents}, la même case.")
        lache([1, 1, 0, 0], BLUE, 2.2)
        lache([0, 1, 0, 1], ORANGE, 2.2)

        self.next_section("\\bleu{Compter les chemins, c’est \\textbf{placer} les pas à droite.}")
        self.play(Indicate(cases[2], color=YELLOW, scale_factor=1.6), run_time=1.2)
        self.wait(0.3)
