#! type animation
#! description {Une grille : première boule en ligne, deuxième en colonne. Sans remise, la diagonale disparaît. En même temps, la grille se replie en deux.}
from manim import *

config.frame_width = 8
config.frame_height = 6.4


class Grille(Scene):
    def bille(self, n, r=0.27):
        sombre, clair = (RED_E, RED_B) if n <= 3 else (GREEN_E, GREEN_B)
        rond = Circle(radius=r, color=[sombre, clair], fill_opacity=1, stroke_width=0, sheen_direction=UL)
        return VGroup(rond, MathTex(str(n), font_size=96 * r, color=WHITE).set_background_stroke(BLACK, 4, 0.5))

    def construct(self):
        c, x0, y0 = 0.86, -1.72, 1.35
        lieu = lambda i, j: np.array([x0 + 0.62 + c * (j - 1), y0 - c * (i - 1), 0])
        lignes = VGroup(*[self.bille(i).move_to([x0 - 0.15, y0 - c * (i - 1), 0]) for i in range(1, 6)])
        colonnes = VGroup(*[self.bille(j).move_to([x0 + 0.62 + c * (j - 1), y0 + 0.78, 0]) for j in range(1, 6)])
        un = Tex("première boule", font_size=32, color=GRAY_A).rotate(PI / 2).move_to([x0 - 0.75, y0 - 2 * c, 0])
        deux = Tex("deuxième boule", font_size=32, color=GRAY_A).move_to([x0 + 0.62 + 2 * c, y0 + 1.35, 0])

        def case(i, j):
            bon = i <= 3 and j <= 3
            fond = Square(side_length=c * 0.92, color=YELLOW if bon else GRAY_D, stroke_width=2.5, fill_color=YELLOW if bon else "#10161c", fill_opacity=0.28 if bon else 1)
            return VGroup(fond, self.bille(i, 0.16).shift([-0.19, 0, 0]), self.bille(j, 0.16).shift([0.19, 0, 0])).move_to(lieu(i, j))

        cases = {(i, j): case(i, j) for i in range(1, 6) for j in range(1, 6)}
        self.add(lignes, colonnes, un, deux)

        self.next_section("\\textbf{Avec remise} : toutes les cases existent. En jaune, deux rouges.")
        self.play(LaggedStart(*[FadeIn(q, scale=0.5) for q in cases.values()], lag_ratio=0.05), run_time=2.6)
        self.wait(0.5)

        self.next_section("\\textbf{Sans remise} : une boule ne sort pas deux fois. La diagonale tombe.")
        self.play(LaggedStart(*[cases[(i, i)].animate(rate_func=rush_into).shift([0, -1.2, 0]).set_opacity(0) for i in range(1, 6)], lag_ratio=0.25), run_time=2.2)
        self.remove(*[cases[(i, i)] for i in range(1, 6)])
        self.wait(0.4)

        self.next_section("\\textbf{En même temps} : l’ordre disparaît. La grille se replie.")
        self.play(FadeOut(un, deux), run_time=0.4)
        plis = [cases[(i, j)].animate(path_arc=0.9).move_to(lieu(j, i)) for i in range(2, 6) for j in range(1, i)]
        self.play(LaggedStart(*plis, lag_ratio=0.12), run_time=2.8)
        for i in range(2, 6):
            for j in range(1, i):
                self.remove(cases[(i, j)])
        self.wait(0.3)

        self.next_section("\\bleu{Deux fois moins de cases partout : la \\textbf{part de jaune} ne change pas.}")
        haut = [cases[(i, j)] for i in range(1, 6) for j in range(i + 1, 6)]
        jumelles = [cases[(j, i)] for i in range(1, 6) for j in range(i + 1, 6)]
        self.play(*[h.animate(rate_func=there_and_back_with_pause).shift([0.1, 0.1, 0]) for h in haut], *[FadeIn(q, rate_func=there_and_back_with_pause) for q in jumelles], run_time=2.4)
        self.remove(*jumelles)
        contour = VGroup(*[SurroundingRectangle(cases[q], color=YELLOW, buff=0.02, stroke_width=5) for q in [(1, 2), (1, 3), (2, 3)]])
        self.play(LaggedStart(*[Create(q) for q in contour], lag_ratio=0.3), run_time=1.2)
        self.wait(0.3)
