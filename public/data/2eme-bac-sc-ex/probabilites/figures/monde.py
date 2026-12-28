#! type animation
#! description {Seize boules, les bleues plus nombreuses. Certaines portent une étoile. On ne garde que les étoilées : les rouges deviennent majoritaires.}
from manim import *

config.frame_width = 8
config.frame_height = 5.8


class Monde(Scene):
    def bille(self, rouge, etoile, r=0.42):
        sombre, clair = (RED_E, RED_B) if rouge else (BLUE_E, BLUE_B)
        g = VGroup(Circle(radius=r, color=[sombre, clair], fill_opacity=1, stroke_width=0, sheen_direction=UL))
        if etoile:
            g.add(Star(n=5, outer_radius=r * 0.62, color=YELLOW, fill_opacity=1, stroke_width=0))
        return g

    def construct(self):
        genre = ["R*", "B", "B", "R", "B", "B*", "R*", "B", "B", "R*", "B", "B", "R", "B", "B*", "R*"]
        billes = VGroup(*[self.bille(g[0] == "R", "*" in g) for g in genre])
        for k, b in enumerate(billes):
            b.move_to([1.18 * (k % 4 - 1.5), 1.18 * (1.5 - k // 4), 0])
        cadre = RoundedRectangle(width=5.1, height=5.1, corner_radius=0.3, color=GRAY_B, stroke_width=4)
        self.add(cadre, billes)

        self.next_section("On tire une boule. Les bleues sont \\textbf{plus nombreuses}.")
        self.wait(0.4)
        self.play(LaggedStart(*[b.animate(rate_func=there_and_back).scale(1.15) for b, g in zip(billes, genre) if g[0] == "B"], lag_ratio=0.12), run_time=2)
        self.wait(0.5)

        self.next_section("On apprend une chose : la boule tirée \\textbf{porte une étoile}.")
        garde = [b for b, g in zip(billes, genre) if "*" in g]
        autres = [b for b, g in zip(billes, genre) if "*" not in g]
        self.play(LaggedStart(*[b.animate(rate_func=there_and_back).scale(1.18) for b in garde], lag_ratio=0.12), run_time=1.6)
        self.play(*[b.animate.set_opacity(0.16) for b in autres], run_time=1)

        self.next_section("Les autres boules ne comptent plus. L’univers \\textbf{rétrécit}.")
        petit = RoundedRectangle(width=5.4, height=3.7, corner_radius=0.3, color=YELLOW, stroke_width=5).set_glow(0.2, 0.6)
        self.play(*[FadeOut(b, scale=0.3) for b in autres], run_time=0.8)
        rouges = [b for b, g in zip(billes, genre) if g == "R*"]
        bleues = [b for b, g in zip(billes, genre) if g == "B*"]
        ordre = rouges[:2] + bleues[:1] + rouges[2:] + bleues[1:]
        self.play(Transform(cadre, petit),
                  *[b.animate(path_arc=0.4).scale(1.55).move_to([1.6 * (k % 3 - 1), 0.8 - 1.6 * (k // 3), 0]) for k, b in enumerate(ordre)], run_time=1.8)

        self.next_section("\\bleu{Dans ce petit univers, les rouges dominent : \\textbf{savoir} change la chance.}")
        self.play(LaggedStart(*[b.animate(rate_func=there_and_back).scale(1.05) for b in rouges], lag_ratio=0.15), run_time=1.6)
        self.wait(0.4)
