from manim import *
from itertools import combinations


class Paires(Scene):
    """Quatre boules vertes, deux rouges : quinze paires, dont huit mixtes."""

    def boule(self, couleur, points):
        disque = Circle(radius=0.3, color=couleur, fill_color=couleur, fill_opacity=1, stroke_width=0)
        places = {1: [ORIGIN], 2: [DL, UR], 3: [DL, ORIGIN, UR], 4: [DL, DR, UL, UR]}[points]
        marques = VGroup(*[Dot(0.1 * p, radius=0.045, color=BLACK) for p in places])
        return VGroup(disque, marques)

    def construct(self):
        boules = VGroup(*[self.boule(GREEN, i) for i in range(1, 5)], *[self.boule(RED, i) for i in range(1, 3)])
        boules.arrange(RIGHT, buff=0.7).scale(1.7)

        self.next_section("On tire simultanément deux boules parmi quatre vertes et deux rouges.")
        self.play(LaggedStart(*[GrowFromCenter(b) for b in boules], lag_ratio=0.15))
        self.play(boules.animate.scale(0.6).to_edge(UP, buff=0.5))

        cartes = VGroup()
        genres = []
        for i, j in combinations(range(6), 2):
            cadre = RoundedRectangle(width=1.7, height=0.95, corner_radius=0.15, color=GRAY_C, stroke_width=2, fill_color=BLACK, fill_opacity=1)
            duo = VGroup(boules[i].copy(), boules[j].copy()).arrange(RIGHT, buff=0.12).scale(0.95)
            cartes.add(VGroup(cadre, duo))
            genres.append("mixte" if i < 4 <= j else "verte" if j < 4 else "rouge")
        cartes.arrange_in_grid(rows=3, cols=5, buff=(0.45, 0.3)).shift(0.35 * DOWN)

        self.play(LaggedStart(*[
            AnimationGroup(FadeIn(c[0], scale=0.6), TransformFromCopy(VGroup(boules[i], boules[j]), c[1]))
            for c, (i, j) in zip(cartes, combinations(range(6), 2))
        ], lag_ratio=0.12), run_time=4)
        self.add(cartes)
        total = MathTex("15", r"\text{ paires équiprobables}").to_edge(DOWN, buff=0.45)
        self.play(Write(total))
        self.wait(0.5)

        self.next_section("Les paires se rangent par couleur.")
        rangs = {"verte": 0, "rouge": 0, "mixte": 0}
        gauche = {"verte": -5.65, "rouge": -1.35, "mixte": 1.25}
        colonnes = {"verte": 2, "rouge": 1, "mixte": 3}
        mouvements = []
        for c, g in zip(cartes, genres):
            n = rangs[g]
            rangs[g] += 1
            x = gauche[g] + 1.95 * (n % colonnes[g])
            y = 1.15 - 1.2 * (n // colonnes[g])
            mouvements.append(c.animate(path_arc=0.5).move_to([x, y, 0]))
        plateaux = VGroup(*[
            RoundedRectangle(width=w, height=3.75, corner_radius=0.2, color=c, stroke_width=2.5, fill_opacity=0.07).move_to([x, -0.05, 0])
            for w, c, x in [(4.05, GREEN, -4.67), (2.1, RED, -1.35), (6.0, BLUE, 3.2)]
        ]).set_z_index(-1)
        self.play(LaggedStart(*mouvements, lag_ratio=0.04), FadeIn(plateaux), FadeOut(total), run_time=2.5)

        nombres = VGroup(*[
            MathTex(str(rangs[g]), color=c, font_size=64).next_to(p, DOWN, buff=0.25)
            for g, c, p in zip(rangs, [GREEN, RED, BLUE], plateaux)
        ])
        self.play(LaggedStart(*[FadeIn(n, shift=0.3 * UP) for n in nombres], lag_ratio=0.3))
        self.wait(0.5)

        self.next_section("Six paires vertes et une rouge font sept paires de même couleur.")
        meme = VGroup(*[c for c, g in zip(cartes, genres) if g != "mixte"], plateaux[0], plateaux[1])
        self.play(Circumscribe(VGroup(plateaux[0], plateaux[1]), color=ORANGE, buff=0.08))
        somme = MathTex("6", "+", "1", "=", "7", font_size=64).move_to([-3.6, nombres[0].get_y(), 0])
        somme[0].set_color(GREEN)
        somme[2].set_color(RED)
        self.play(ReplacementTransform(nombres[0], somme[0]), ReplacementTransform(nombres[1], somme[2]), FadeIn(somme[1], somme[3], somme[4]))
        self.wait(0.5)

        self.next_section("Les autres sont mixtes : 15 − 7 = 8 paires.")
        calcul = MathTex("15", "-", "7", "=", "8", font_size=64).move_to(nombres[2])
        calcul[4].set_color(BLUE)
        self.play(meme.animate.fade(0.8), FadeOut(somme[:4]))
        self.play(ReplacementTransform(somme[4], calcul[2]), FadeIn(calcul[0], calcul[1], calcul[3]), ReplacementTransform(nombres[2], calcul[4]), run_time=1.4)
        self.wait(0.5)
        proba = MathTex(r"P(\text{deux couleurs})", "=", r"\frac{8}{15}", font_size=56).move_to([-3.4, -0.05, 0])
        proba[2].set_color(BLUE)
        self.play(FadeOut(meme), Write(proba[:2]))
        self.play(TransformFromCopy(calcul[4], proba[2]))
        self.play(Create(SurroundingRectangle(proba[2], color=ORANGE, buff=0.15)))
        self.wait()
