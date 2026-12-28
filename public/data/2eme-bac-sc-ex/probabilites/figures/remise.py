#! type animation
#! description {La même urne deux fois : à gauche la boule tirée revient, à droite elle reste dehors. À la fin, l’urne de gauche est pleine, celle de droite presque vide.}
from manim import *

config.frame_width = 8
config.frame_height = 5.8


class Remise(Scene):
    def bille(self, n, r=0.36):
        sombre, clair = [(RED_E, RED_B), (GREEN_E, GREEN_B), (BLUE_E, BLUE_B), (GOLD_E, GOLD_B)][n - 1]
        rond = Circle(radius=r, color=[sombre, clair], fill_opacity=1, stroke_width=0, sheen_direction=UL)
        return VGroup(rond, MathTex(str(n), font_size=100 * r, color=WHITE).set_background_stroke(BLACK, 5, 0.5))

    def construct(self):
        places = [[-0.42, 0.42, 0], [0.42, 0.42, 0], [-0.42, 1.22, 0], [0.42, 1.22, 0]]
        cotes = {-1: "avec remise", 1: "sans remise"}
        fond = -2.55
        urnes, noms, cases, billes = VGroup(), VGroup(), {}, {}
        for s, nom in cotes.items():
            x = 2 * s
            urnes.add(VMobject(color=GRAY_A, stroke_width=4).set_points_as_corners([[x - 1.05, fond + 2.05, 0], [x - 0.95, fond, 0], [x + 0.95, fond, 0], [x + 1.05, fond + 2.05, 0]]))
            noms.add(Tex(nom, font_size=36, color=YELLOW if s < 0 else ORANGE).move_to([x, 2.5, 0]))
            cases[s] = VGroup(*[Circle(radius=0.4, color=GRAY_C, stroke_width=2.5).move_to([x + 0.98 * (k - 1), 1.5, 0]) for k in range(3)])
            billes[s] = [self.bille(n + 1).move_to([x + p[0], fond + p[1], 0]) for n, p in enumerate(places)]
        separe = DashedLine([0, -2.6, 0], [0, 2.7, 0], color=GRAY_D, stroke_width=2)
        self.add(urnes, noms, separe, cases[-1], cases[1], *billes[-1], *billes[1])

        def monte(s, n, k):
            b = billes[s][n - 1]
            but = cases[s][k].get_center()
            return b.animate(path_arc=0.5 * s).move_to(but)

        self.next_section("Premier tirage : quatre boules au choix, des deux côtés.")
        self.wait(0.3)
        self.play(monte(-1, 3, 0), monte(1, 3, 0), run_time=1.4)

        def rend(n, k):
            """À gauche, la boule laisse sa trace dans la case, puis retourne dans l'urne."""
            trace = billes[-1][n - 1].copy().set_opacity(0.45)
            self.add(trace, billes[-1][n - 1])
            p = places[n - 1]
            self.play(billes[-1][n - 1].animate(path_arc=0.5).move_to([-2 + p[0], fond + p[1], 0]), run_time=1.2)

        self.next_section("À gauche, on note la boule, puis \\textbf{on la remet}. À droite, elle \\textbf{reste dehors}.")
        rend(3, 0)
        trou = DashedVMobject(Circle(radius=0.36, color=GRAY_B, stroke_width=2.5), num_dashes=14).move_to([2 + places[2][0], fond + places[2][1], 0])
        self.play(Create(trou), run_time=0.6)

        self.next_section("À gauche, la même boule \\textbf{peut ressortir}. À droite, c’est \\textbf{impossible}.")
        self.play(monte(-1, 3, 1), monte(1, 1, 1), run_time=1.4)
        self.play(Flash(cases[-1][1], color=YELLOW, flash_radius=0.5), run_time=0.7)
        rend(3, 1)
        self.play(monte(-1, 2, 2), monte(1, 4, 2), run_time=1.4)
        rend(2, 2)

        self.next_section("\\bleu{\\textbf{Avec remise}, l’urne reste pleine. \\textbf{Sans remise}, elle se vide.}")
        autres = VGroup(*[DashedVMobject(Circle(radius=0.36, color=GRAY_B, stroke_width=2.5), num_dashes=14).move_to([2 + places[n][0], fond + places[n][1], 0]) for n in (0, 3)])
        self.play(Create(autres), run_time=0.8)
        self.play(*[b.animate(rate_func=there_and_back).scale(1.08) for b in billes[-1]], run_time=1)
        self.wait(0.3)
