#! type animation
#! description {Huit résultats de trois lancers d’une pièce se rangent en colonnes selon le nombre de piles : une, trois, trois, une.}
from manim import *
from itertools import product

config.frame_width = 8
config.frame_height = 6


class Pieces(Scene):
    def piece(self, pile, r=0.25):
        teinte = [GOLD_E, "#ffe08a"] if pile else [GRAY_D, GRAY_B]
        return VGroup(Circle(radius=r, color=teinte, fill_opacity=1, stroke_width=0, sheen_direction=UL),
                      Circle(radius=r * 0.8, color=WHITE, stroke_width=1.5).set_opacity(0.5).set_fill(opacity=0),
                      Tex("P" if pile else "F", font_size=84 * r, color=WHITE).set_background_stroke(BLACK, 4, 0.5))

    def construct(self):
        issues = list(product([1, 0], repeat=3))

        def carte(q):
            fond = RoundedRectangle(width=1.8, height=0.68, corner_radius=0.14, color=GRAY_C, stroke_width=2, fill_color="#10161c", fill_opacity=1)
            return VGroup(fond, *[self.piece(p).shift([0.55 * (k - 1), 0, 0]) for k, p in enumerate(q)])

        cartes = VGroup(*[carte(q) for q in issues])
        for k, c in enumerate(cartes):
            c.move_to([-1.05 + 2.1 * (k // 4), 1.7 - 0.95 * (k % 4), 0])

        self.add(cartes[0])
        self.next_section("On lance trois pièces : \\textbf{huit résultats}, tous aussi probables.")
        self.play(LaggedStart(*[FadeIn(c, shift=0.25 * UP) for c in cartes[1:]], lag_ratio=0.25), run_time=2.4)
        self.wait(0.4)

        self.next_section("À chaque résultat, on associe \\textbf{un nombre} : combien de piles ?")
        sol = -1.95
        x = lambda n: 1.95 * (n - 1.5)
        base = Line([-3.85, sol, 0], [3.85, sol, 0], color=GRAY_B, stroke_width=3)
        nombres = VGroup(*[MathTex(str(n), font_size=50, color=YELLOW).move_to([x(n), sol - 0.45, 0]) for n in range(4)])
        dores = VGroup(*[c[k + 1] for c, q in zip(cartes, issues) for k in range(3) if q[k]])
        self.play(LaggedStart(*[p.animate(rate_func=there_and_back).scale(1.25) for p in dores], lag_ratio=0.05), run_time=1.6)
        self.play(Create(base), FadeIn(nombres, shift=0.2 * UP), run_time=0.8)

        self.next_section("Chaque résultat rejoint \\textbf{son nombre}.")
        hauteurs, routes = [0, 0, 0, 0], []
        for c, q in zip(cartes, issues):
            n = sum(q)
            routes.append(c.animate(path_arc=0.4).move_to([x(n), sol + 0.42 + 0.76 * hauteurs[n], 0]))
            hauteurs[n] += 1
        self.play(LaggedStart(*routes, lag_ratio=0.25), run_time=3.6)
        self.wait(0.3)

        self.next_section("\\bleu{Cette règle est une \\textbf{variable aléatoire}. Les colonnes montrent sa loi.}")
        cadres = VGroup(*[SurroundingRectangle(VGroup(*[c for c, q in zip(cartes, issues) if sum(q) == n]), color=YELLOW, buff=0.05, corner_radius=0.15, stroke_width=4) for n in range(4)])
        self.play(LaggedStart(*[Create(c) for c in cadres], lag_ratio=0.3), run_time=1.8)
        self.wait(0.3)
