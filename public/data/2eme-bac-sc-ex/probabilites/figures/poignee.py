#! type animation
#! description {Trois boules, une rouge, une verte, une bleue. L’une après l’autre, elles donnent six tirages. Prises ensemble, elles donnent une seule poignée.}
from manim import *

config.frame_width = 8
config.frame_height = 5.8


class Poignee(Scene):
    def bille(self, c, r=0.3):
        sombre, clair = {"R": (RED_E, RED_B), "V": (GREEN_E, GREEN_B), "B": (BLUE_E, BLUE_B)}[c]
        rond = Circle(radius=r, color=[sombre, clair], fill_opacity=1, stroke_width=0, sheen_direction=UL)
        return VGroup(rond, Tex(c, font_size=84 * r, color=WHITE).set_background_stroke(BLACK, 5, 0.5))

    def construct(self):
        pas = 0.7
        def rangee(mot, x, y):
            return VGroup(*[self.bille(c).move_to([x + pas * (k - 1), y, 0]) for k, c in enumerate(mot)])

        def carte(x, y):
            return RoundedRectangle(width=2.28, height=0.92, corner_radius=0.16, color=GRAY_C, stroke_width=2.5, fill_color="#10161c", fill_opacity=1).move_to([x, y, 0])

        # Une boule, puis une autre, puis la dernière.
        grande = VGroup(*[Circle(radius=0.62, color=GRAY_C, stroke_width=2.5).move_to([1.5 * (k - 1), 0.55, 0]) for k in range(3)])
        rangs = VGroup(*[MathTex(t, font_size=38, color=GRAY_A).move_to([1.5 * (k - 1), 1.62, 0]) for k, t in enumerate([r"1^{\text{re}}", r"2^{\text{e}}", r"3^{\text{e}}"])])
        sac = VGroup(*[self.bille(c, 0.5).move_to([1.25 * (k - 1), -1.75, 0]) for k, c in enumerate("RVB")])
        self.add(grande, rangs, sac)
        self.next_section("On tire trois boules \\textbf{l’une après l’autre} : rouge, verte, bleue.")
        self.play(LaggedStart(*[b.animate(path_arc=-0.4).move_to(g) for b, g in zip(sac, grande)], lag_ratio=0.7), run_time=2.8)
        self.wait(0.3)

        self.next_section("Mêmes boules, \\textbf{autre ordre} : c’est un autre tirage.")
        mots = ["RVB", "RBV", "VRB", "VBR", "BRV", "BVR"]
        lieux = [(-2.62 + 2.5 * (k % 2), 1.35 - 1.35 * (k // 2)) for k in range(6)]
        cartes = VGroup(*[carte(*p) for p in lieux])
        lignes = VGroup(*[rangee(m, *p) for m, p in zip(mots, lieux)])
        self.play(FadeOut(rangs), ReplacementTransform(grande, cartes[0]), ReplacementTransform(sac, lignes[0]), run_time=1.1)
        for k in range(1, 6):
            # Les trois boules de la première carte se reposent dans un autre ordre.
            source = VGroup(*[lignes[0]["RVB".find(c)] for c in mots[k]])
            self.play(FadeIn(cartes[k]), TransformFromCopy(source, lignes[k], path_arc=0.5), run_time=0.95 if k < 3 else 0.6)
        self.wait(0.2)

        self.next_section("On les prend \\textbf{ensemble} : plus de première, ni de dernière.")
        main = Circle(radius=1.05, color=YELLOW, stroke_width=4, fill_color="#10161c", fill_opacity=1).move_to([2.72, 0, 0])
        coeur = {"R": [2.72, 0.42, 0], "V": [2.36, -0.24, 0], "B": [3.08, -0.24, 0]}
        self.play(Create(main), run_time=0.8)
        tas = VGroup(*[VGroup(*[self.bille(c, 0.34).move_to(coeur[c]) for c in m]) for m in mots])
        self.play(LaggedStart(*[TransformFromCopy(l, t, path_arc=-0.4) for l, t in zip(lignes, tas)], lag_ratio=0.22), run_time=3)
        self.play(Flash(main, color=YELLOW, flash_radius=1.15, line_length=0.2), run_time=0.8)

        self.next_section("\\bleu{\\textbf{Six} tirages successifs, \\textbf{une seule} poignée.}")
        self.play(LaggedStart(*[Circumscribe(c, color=WHITE, buff=0.03, run_time=1) for c in cartes], lag_ratio=0.12), run_time=1.7)
        self.play(main.animate.set_glow(0.25, 0.7), run_time=0.7)
        self.wait(0.3)
