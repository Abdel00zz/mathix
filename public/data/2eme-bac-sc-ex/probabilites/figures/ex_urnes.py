#! type animation
#! description {Deux urnes de vingt boules : une rouge dans la première, trois dans la seconde. On en choisit une les yeux fermés, et une rouge en sort.}
from manim import *

config.frame_width = 8
config.frame_height = 5.6


class UrneCachee(Scene):
    def bille(self, rouge, r=0.19):
        teinte = [RED_E, RED_B] if rouge else [GRAY_B, WHITE]
        return Circle(radius=r, color=teinte, fill_opacity=1, stroke_width=0, sheen_direction=UL)

    def construct(self):
        fond = -2.05
        rouges = {-1: [7], 1: [3, 11, 14]}
        urnes, billes, noms = {}, {}, VGroup()
        for s in (-1, 1):
            x = 2 * s
            urnes[s] = VMobject(color=GRAY_A, stroke_width=4).set_points_as_corners([[x - 1.32, fond + 2.4, 0], [x - 1.2, fond, 0], [x + 1.2, fond, 0], [x + 1.32, fond + 2.4, 0]])
            billes[s] = VGroup(*[self.bille(k in rouges[s]).move_to([x + 0.44 * (k % 5 - 2), fond + 0.25 + 0.44 * (k // 5), 0]) for k in range(20)])
            noms.add(MathTex("U_1" if s < 0 else "U_2", font_size=42).move_to([x, fond - 0.42, 0]))
        self.add(urnes[-1], urnes[1], billes[-1], billes[1], noms)

        self.next_section("Vingt boules dans chaque urne. Les \\textbf{rouges} sont rares.")
        self.play(LaggedStart(*[billes[s][k].animate(rate_func=there_and_back).scale(1.5) for s in (-1, 1) for k in rouges[s]], lag_ratio=0.3), run_time=2)

        self.next_section("On choisit une urne \\textbf{au hasard}, sans la voir.")
        rideau = RoundedRectangle(width=7.4, height=3.5, corner_radius=0.2, color=GRAY_C, stroke_width=3, fill_color="#1a2230", fill_opacity=1).move_to([0, -0.95, 0])
        doute = Tex("?", font_size=150, color=GRAY_A).move_to(rideau)
        self.play(FadeIn(rideau, shift=2.5 * DOWN), run_time=1)
        self.play(FadeIn(doute, scale=0.5), run_time=0.5)

        self.next_section("La boule tirée est \\textbf{rouge}.")
        tiree = self.bille(True, 0.42).move_to([0, 0.2, 0])
        self.play(tiree.animate(rate_func=ease_out_cubic).move_to([0, 1.85, 0]), run_time=1.2)
        self.play(tiree.animate.set_glow(0.3, 0.7), run_time=0.5)

        self.next_section("\\bleu{De quelle urne vient-elle \\textbf{le plus souvent} ?}")
        self.play(rideau.animate.set_opacity(0), FadeOut(doute), run_time=1)
        blanches = VGroup(*[billes[s][k] for s in (-1, 1) for k in range(20) if k not in rouges[s]])
        self.play(blanches.animate.set_opacity(0.18), run_time=0.8)
        self.play(LaggedStart(*[billes[s][k].animate.scale(1.25) for s in (-1, 1) for k in rouges[s]], lag_ratio=0.15), run_time=1)
        self.wait(0.3)
