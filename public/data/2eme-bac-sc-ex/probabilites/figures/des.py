#! type animation
#! description {Trente-six couples de deux dés, rangés en carré, tombent dans onze colonnes selon leur somme. La colonne du sept est la plus haute.}
from manim import *

config.frame_width = 8
config.frame_height = 6.4


class Des(Scene):
    def construct(self):
        c = 0.66
        def tuile(i, j):
            carre = RoundedRectangle(width=c * 0.92, height=c * 0.92, corner_radius=0.09, color=GRAY_C, stroke_width=2, fill_color="#10161c", fill_opacity=1)
            return VGroup(carre, MathTex(str(i), font_size=32, color=BLUE_B).shift([-0.14, 0, 0]), MathTex(str(j), font_size=32, color=ORANGE).shift([0.14, 0, 0]))

        tuiles = {}
        for i in range(1, 7):
            for j in range(1, 7):
                tuiles[(i, j)] = tuile(i, j).move_to([c * (j - 3.5), c * (3.5 - i) + 0.1, 0])
        tout = VGroup(*tuiles.values())
        de_b = Tex("dé bleu", font_size=34, color=BLUE_B).rotate(PI / 2).next_to(tout, LEFT, buff=0.3)
        de_o = Tex("dé orange", font_size=34, color=ORANGE).next_to(tout, UP, buff=0.25)

        ombres = VGroup(*[t.copy().set_opacity(0.22) for t in tout])
        self.add(de_b, de_o, ombres)
        self.next_section("Un dé bleu, un dé orange : chaque case est un \\textbf{couple}.")
        self.play(LaggedStart(*[FadeIn(t, scale=0.5) for t in tout], lag_ratio=0.05), run_time=2.4)

        self.next_section("Le bleu et l’orange échangés : ce sont \\textbf{deux couples}, pas un seul.")
        paire = VGroup(tuiles[(3, 4)], tuiles[(4, 3)])
        marques = VGroup(*[SurroundingRectangle(p, color=YELLOW, buff=0.02, stroke_width=5, corner_radius=0.1) for p in paire])
        self.play(Create(marques), run_time=0.8)
        self.wait(0.8)
        self.play(FadeOut(marques), run_time=0.4)

        self.next_section("Chaque couple tombe dans la colonne de \\textbf{sa somme}.")
        sol = -2.35
        x = lambda s: 0.685 * (s - 7)
        pieds = VGroup(*[MathTex(str(s), font_size=36, color=GRAY_A).move_to([x(s), sol - 0.36, 0]) for s in range(2, 13)])
        base = Line([x(2) - 0.4, sol, 0], [x(12) + 0.4, sol, 0], color=GRAY_B, stroke_width=3)
        self.remove(ombres)
        self.play(FadeOut(de_b, de_o), FadeIn(pieds, base), run_time=0.7)
        chutes = []
        for s in range(2, 13):
            colonne = [(i, s - i) for i in range(6, 0, -1) if 1 <= s - i <= 6]
            for k, q in enumerate(colonne):
                chutes.append(tuiles[q].animate(path_arc=0.3).move_to([x(s), sol + 0.04 + c * (k + 0.5), 0]))
        self.play(LaggedStart(*chutes, lag_ratio=0.05), run_time=4)

        self.next_section("\\bleu{Les couples ont \\textbf{la même chance}. Les sommes, non.}")
        sept = SurroundingRectangle(VGroup(*[tuiles[(i, 7 - i)] for i in range(1, 7)]), color=YELLOW, buff=0.04, stroke_width=5, corner_radius=0.1).set_glow(0.2, 0.6)
        deux = SurroundingRectangle(tuiles[(1, 1)], color=YELLOW, buff=0.04, stroke_width=5, corner_radius=0.1)
        self.play(Create(sept), run_time=1)
        self.play(Create(deux), run_time=0.7)
        self.wait(0.4)
